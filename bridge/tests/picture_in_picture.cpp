// Checks that a page's Picture-in-Picture request opens a floating panel, and that the bridge can be torn down while
// that panel is open.

#include <antheos_ladybird.h>

#include <chrono>
#include <filesystem>
#include <iostream>
#include <string>

#include "dev_options.h"

namespace {

struct Events {
    std::string title;
};

void on_event(void* context, AntheosLadybirdEvent const* event) {
    auto& events = *static_cast<Events*>(context);
    if (event->kind == ANTHEOS_LADYBIRD_TITLE && event->text)
        events.title = event->text;
}

bool check(int32_t result, char const* operation) {
    if (result == 0)
        return true;
    std::cerr << operation << " failed: " << antheos_ladybird_last_error() << '\n';
    return false;
}

} // namespace

int main(int argc, char** argv) {
    apply_dev_options_from_environment();
    if (argc != 5) {
        std::cerr << "usage: antheos_ladybird_picture_in_picture <resource-dir> <profile-dir> <page> <video>\n";
        return 2;
    }
    // A file page may read only files in its own folder, so the page and its video are copied into one. The page takes
    // the video's file URL from its fragment.
    namespace fs = std::filesystem;
    auto folder = fs::temp_directory_path() / "antheos-picture-in-picture";
    std::error_code error;
    fs::remove_all(folder, error);
    fs::create_directories(folder);
    auto page = folder / fs::path(argv[3]).filename();
    auto video = folder / fs::path(argv[4]).filename();
    fs::copy_file(argv[3], page);
    fs::copy_file(argv[4], video);
    std::string url = "file://" + page.string() + "#file://" + video.string();

    Events events;
    AntheosLadybird* bridge = nullptr;
    if (!check(antheos_ladybird_create(argv[1], argv[2], on_event, &events, &bridge), "create"))
        return 1;

    AntheosLadybirdView* view = nullptr;
    if (!check(antheos_ladybird_create_view(bridge, 1, &view), "create view") ||
        !check(antheos_ladybird_set_visible(view, 1), "show view") ||
        !check(antheos_ladybird_resize(view, 1024, 768, 1.0), "resize view") ||
        !check(antheos_ladybird_load(view, url.c_str()), "load page"))
        return 1;

    auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(30);
    auto pending = [&] {
        return events.title != "pip-entered" && events.title.rfind("pip-failed", 0) != 0 &&
               std::chrono::steady_clock::now() < deadline;
    };
    // The video is ready once the page says so. A click then gives the page the user gesture that PiP needs.
    while (events.title != "pip-ready" && pending()) {
        (void)antheos_ladybird_wait(bridge, 100000);
        (void)antheos_ladybird_pump(bridge);
    }
    AntheosLadybirdMouseEvent press{};
    press.type = ANTHEOS_LADYBIRD_MOUSE_DOWN;
    press.x = 100;
    press.y = 100;
    press.button = ANTHEOS_LADYBIRD_BUTTON_PRIMARY;
    press.buttons = ANTHEOS_LADYBIRD_BUTTON_PRIMARY;
    press.click_count = 1;
    AntheosLadybirdMouseEvent release = press;
    release.type = ANTHEOS_LADYBIRD_MOUSE_UP;
    release.buttons = 0;
    if (!check(antheos_ladybird_mouse_event(view, &press), "press") ||
        !check(antheos_ladybird_mouse_event(view, &release), "release"))
        return 1;
    while (pending()) {
        (void)antheos_ladybird_wait(bridge, 100000);
        (void)antheos_ladybird_pump(bridge);
    }

    bool entered = events.title == "pip-entered";
    if (!entered)
        std::cerr << "picture-in-picture did not open; last title: \"" << events.title << "\"\n";

    // The panel stays open while the bridge is torn down, so teardown must close it first.
    antheos_ladybird_destroy_view(view);
    antheos_ladybird_destroy(bridge);
    return entered ? 0 : 1;
}
