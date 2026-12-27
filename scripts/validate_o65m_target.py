#!/usr/bin/env python3
"""Validate Redmi Watch 5 eSIM (o65m, FW 3.110.078) target metadata, symbols, header sync, and i18n pack."""

from __future__ import annotations

import json
import re
import sys
import tomllib
from pathlib import Path

TARGET_ID = "redmi-watch-5-esim-3.110.078"
HEADER_SYMBOL_MAP = {
    "CANOPUS_SUP_VIBRATOR_RUN": "redmi-watch-5-esim-3.110.078.vibrator.vibrator_run.json",
    "CANOPUS_SUP_VIBRATOR_CANCEL": "redmi-watch-5-esim-3.110.078.vibrator.vibrator_cancel.json",
    "CANOPUS_SUP_INSMOD": "redmi-watch-5-esim-3.110.078.modlib.insmod.json",
    "FW_APP_LOOKUP": "redmi-watch-5-esim-3.110.078.app_registry.app_lookup.json",
    "FW_APP_INSTALL": "redmi-watch-5-esim-3.110.078.app_registry.app_install.json",
}


def main() -> int:
    repo = Path(__file__).resolve().parent.parent
    target_dir = repo / "targets" / TARGET_ID
    errors: list[str] = []

    # 1. target.toml
    toml_path = target_dir / "target.toml"
    with toml_path.open("rb") as f:
        tcfg = tomllib.load(f)
    if tcfg.get("cpu") != "cortex-m55":
        errors.append(f"target.toml cpu expected 'cortex-m55', got {tcfg.get('cpu')!r}")
    if tcfg.get("architecture") != "armv8.1-m.main":
        errors.append(f"target.toml architecture expected 'armv8.1-m.main', got {tcfg.get('architecture')!r}")

    # 2. Symbol JSONs + Schema validation
    sym_dir = target_dir / "symbols"
    sym_files = sorted(sym_dir.glob("*.json"))
    if not sym_files:
        errors.append("No symbol JSON files found")

    schema_path = repo / "tools" / "canopus-core" / "schemas" / "symbol.schema.json"
    validator = None
    if schema_path.exists():
        try:
            import jsonschema  # type: ignore

            schema = json.loads(schema_path.read_text(encoding="utf-8"))
            validator = jsonschema.Draft7Validator(schema)
        except ImportError:
            validator = None

    sym_by_name: dict[str, dict] = {}
    for sf in sym_files:
        try:
            data = json.loads(sf.read_text(encoding="utf-8"))
        except Exception as exc:
            errors.append(f"{sf.name}: invalid JSON ({exc})")
            continue
        sym_by_name[sf.name] = data
        if validator is not None:
            for err in validator.iter_errors(data):
                errors.append(f"{sf.name}: schema error: {err.message}")
        else:
            # Thumb callable addresses only exist for functions. Data,
            # globals and strings still require the target entry address.
            required = ["symbol_id", "target_id", "name", "kind", "entry_address"]
            if data.get("kind") == "function":
                required.append("callable_address")
            for req in required:
                if req not in data:
                    errors.append(f"{sf.name}: missing required key {req!r}")

    # 3. Header address consistency
    hdr_path = target_dir / "generated" / "canopus_target_config.h"
    hdr_text = hdr_path.read_text(encoding="utf-8")
    for macro, sym_file in HEADER_SYMBOL_MAP.items():
        m = re.search(rf"#define\s+{re.escape(macro)}\s+(?:\(|UINT32_C\()?(0x[0-9a-fA-F]+)", hdr_text)
        if not m:
            errors.append(f"{hdr_path.name}: macro {macro} not found")
            continue
        hdr_addr = int(m.group(1), 16)
        sym_data = sym_by_name.get(sym_file)
        if not sym_data:
            errors.append(f"Missing symbol file {sym_file} for {macro}")
            continue
        sym_addr = int(str(sym_data.get("callable_address", "0x0")), 16)
        if hdr_addr != sym_addr:
            errors.append(f"{macro}: header 0x{hdr_addr:08x} != symbol {sym_file} 0x{sym_addr:08x}")

    # 4. i18n pack in-memory build check
    sys.path.insert(0, str(repo / "scripts"))
    import build_i18n_pack  # type: ignore

    pack_bytes = build_i18n_pack.build_pack_bytes()
    if not pack_bytes or len(pack_bytes) < 64:
        errors.append(f"build_i18n_pack.build_pack_bytes() returned unexpectedly small payload: {len(pack_bytes)}")

    if errors:
        for e in errors:
            print(f"[FAIL] {e}", file=sys.stderr)
        return 1

    print(
        f"validate_o65m_target: OK (cpu={tcfg['cpu']}, arch={tcfg['architecture']}, "
        f"symbols={len(sym_files)}, header_macros={len(HEADER_SYMBOL_MAP)}, i18n_bytes={len(pack_bytes)})"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
