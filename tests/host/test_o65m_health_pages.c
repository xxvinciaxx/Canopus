/* Compile separately for each page via scripts/test_o65m_health_pages.sh.
 * Exercise the actual UI tree builder with synthetic values. No device calls. */
#include <assert.h>
#include <string.h>
#include "canopus_module_entry.h"
#undef CANOPUS_MODULE_ENTRY
#define CANOPUS_MODULE_ENTRY(descriptor_) /* Never install the device constructor. */
#if defined(PAGE_SLEEP)
#include "../../modules/sleep-h4-o65m/src/sleep_h4.c"
#elif defined(PAGE_PRESSURE)
#include "../../modules/pressure-h4-o65m/src/pressure_h4.c"
#else
#include "../../modules/breath-h4-o65m/src/breath_h4.c"
#endif

static const struct canopus_ui_obj ui = {
    .tree_begin = canopus_ui_tree_begin, .tree_commit = canopus_ui_tree_commit,
    .tree_abort = canopus_ui_tree_abort, .end = canopus_ui_end,
    .navigation_page = canopus_ui_navigation_page, .section = canopus_ui_section,
    .text = canopus_ui_text, .status_row = canopus_ui_status_row,
    .action_row = canopus_ui_action_row, .button = canopus_ui_button,
    .component = canopus_ui_component, .node_set_style = canopus_ui_node_set_style,
    .node_set_visual = canopus_ui_node_set_visual, .node_set_layout = canopus_ui_node_set_layout
};
static const struct canopus_context_v1 ctx = { .ui = &ui };
static struct canopus_ui_context_v1 page;
static struct canopus_ui_snapshot_v1 snapshot;

static int32_t capture(void *cookie, const struct canopus_ui_snapshot_v1 *s)
{
    (void)cookie;
    snapshot = *s;
    return 0;
}

static const struct canopus_ui_backend_v1 backend = {
    sizeof(backend), CANOPUS_UI_ABI_MAJOR, CANOPUS_UI_ABI_MINOR,
    CANOPUS_UI_CAP_EXTENDED_COMPONENTS | CANOPUS_UI_CAP_STYLE | CANOPUS_UI_CAP_LAYOUT |
    CANOPUS_UI_CAP_VALUES | CANOPUS_UI_CAP_IMAGE | CANOPUS_UI_CAP_PROGRESS |
    CANOPUS_UI_CAP_VISUAL, capture, 0
};

static unsigned node(uint32_t key)
{
    for (unsigned i = 0; i < snapshot.node_count; ++i)
        if (snapshot.nodes[i].key == key) return i;
    assert(0 && "missing UI node");
    return 0;
}

static void check_page(unsigned image, int size, unsigned card)
{
    assert(render(&ctx, &page) == CANOPUS_UI_OK);
    unsigned i = node(image);
    assert(snapshot.nodes[i].type == CANOPUS_UI_NODE_IMAGE);
    assert(snapshot.values[i].resource_id != 0);
    assert(snapshot.layouts[i].width == size && snapshot.layouts[i].height == size);
    assert(snapshot.styles[node(card)].corner_radius == 26);
    assert(snapshot.visuals[node(card)].flags & CANOPUS_UI_VISUAL_FLAG_BACKGROUND_RGB);
}

int main(void)
{
    (void)s_descriptor;
    assert(canopus_ui_context_init(&page, &backend, 0, 0, 0) == CANOPUS_UI_OK);
#if defined(PAGE_SLEEP)
    check_page(3, 80, 2);
    s_sleep.has_data = s_sleep.has_stages = 1;
    s_sleep.total_min = 450;
    s_hrv.valid = 1;
    s_hrv.rmssd = 42;
    s_hrv.sdnn = 56;
    s_hrv.score = 83;
    s_hrv.hr = 64;
    check_page(3, 80, 7);
    assert(!strcmp(snapshot.strings + snapshot.nodes[node(16)].secondary_off, "42 ms"));
    assert(!strcmp(snapshot.strings + snapshot.nodes[node(21)].secondary_off, "56 ms"));
    assert(snapshot.values[node(17)].value == 83);
#elif defined(PAGE_PRESSURE)
    check_page(3, 80, 2);
    s_pr.has_detail = s_pr.has_dist = 1;
    for (int tier = 1; tier <= 4; ++tier) {
        s_pr.tier = tier;
        s_pr.latest = tier * 24;
        check_page(3, 160, 7);
        assert(snapshot.values[node(5)].value == s_pr.latest);
        assert(!strcmp(snapshot.strings + snapshot.nodes[node(3)].primary_off, tier_image_path(tier)));
    }
#else
    breath_engine_init(&s_eng);
    check_page(2, 64, 10);
    assert(h4_breath_fill(0) == 0 && h4_breath_fill(500) == 500 && h4_breath_fill(1000) == 1000);
    for (unsigned i = 1; i <= 1000; ++i) assert(h4_breath_fill(i) >= h4_breath_fill(i - 1));
    s_eng.preset_idx = BREATH_PRESET_DEEP;
    breath_engine_start(&s_eng);
    for (int i = 0; i < 300; ++i) {
        check_page(2, 64, 39);
        assert(snapshot.values[node(42)].value == (int)h4_breath_fill(s_eng.phase_permille));
        assert(snapshot.values[node(46)].value == s_eng.session_permille);
        breath_engine_step(&s_eng, 200);
    }
    check_page(2, 64, 30);
#endif
    return 0;
}
