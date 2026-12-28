# AstroLink 0.1.5 for o65m

This build targets REDMI Watch 5 eSIM 3.110.078. It uses the SDK in this tree. The Hybrid release builds the same Rust sources under `canopus/modules/astrolink-o65m` with SDK paths pointing at its `_canopus` checkout. Keep both copies in sync.

Run `cargo test --manifest-path modules/astrolink-o65m/Cargo.toml --lib` and `make -B -C tests/host test-supervisor`. Build and verify the ARM package against the same SDK revision as the Supervisor.

The o65m build uses JS_NewCFunction3 with the function prototype from the active QuickJS context. Version 0.1.5 adds the firmware entry check before registration. Run the paired Hybrid and SDK host tests whenever this adapter changes.

## Diagnosis

The module status writer publishes four u32 words. Interpret the last two as i32. The first is 0x41535431, followed by stage, activation error and detail. Stage 1 checks identity, 2 installs runtime services, 3 registers the extension and 4 means the module activated. The extension runs for new QuickApps only.

- Activation errors 4011 and 4012 indicate unavailable time services. Timer creation and start errors now use the 5100 and 5200 ranges. The raw backend result is available in detail.
- 4101 through 4103 indicate Framework validation failures. 4105 rejects an invalid ring before any links change. A circular empty ring is valid even before the Framework exists.
- Detail 105 means registration completed. Detail 203 requires successful publication to a new JS owner. 204 indicates an existing owner. Negative details -1200 through -1203 indicate an invalid context, runtime, application or dispatch table. -1204 through -1207 indicate owner creation, object allocation, method definition or global publication failure.
- The 100 ms timer parks on the first idle tick. Session slots stay live through asynchronous shutdown and queued completions must drain before parking.

A failed live start clears the boot intent unless an older verified generation is selected for rollback. The o65m Supervisor guards both live and boot activation with a persistent marker. A marker left by an interrupted start causes isolation on restore (activation error -28). The marker covers synchronous startup only.

Host tests and ARM verification do not establish device compatibility. Device checks still needed include Store-open and cold-boot activation, new QuickApp launch and teardown, repeated session open/close, sleep power, eSIM coexistence and BLE messaging.
