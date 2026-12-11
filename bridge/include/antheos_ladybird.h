#ifndef ANTHEOS_LADYBIRD_H
#define ANTHEOS_LADYBIRD_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct AntheosLadybird AntheosLadybird;
typedef struct AntheosLadybirdView AntheosLadybirdView;
typedef struct AntheosLadybirdWaker AntheosLadybirdWaker;

typedef enum {
    ANTHEOS_LADYBIRD_NAVIGATION = 1,
    ANTHEOS_LADYBIRD_TITLE = 2,
    ANTHEOS_LADYBIRD_LOADING = 3,
    ANTHEOS_LADYBIRD_FRAME = 4,
    ANTHEOS_LADYBIRD_HISTORY = 5, /* Whether the view can go back or forward changed. */
    ANTHEOS_LADYBIRD_FAVICON = 6,
    ANTHEOS_LADYBIRD_NEW_TAB,
    ANTHEOS_LADYBIRD_CONTEXT_MENU,
    ANTHEOS_LADYBIRD_CLIPBOARD,
    ANTHEOS_LADYBIRD_IME_CARET,
    ANTHEOS_LADYBIRD_NAVIGATION_COMMITTED = 11,
    ANTHEOS_LADYBIRD_DOWNLOAD = 12,
    ANTHEOS_LADYBIRD_FIND_RESULT = 13,
    ANTHEOS_LADYBIRD_SELECTED_TEXT = 14,
    ANTHEOS_LADYBIRD_PEEK = 15,
    ANTHEOS_LADYBIRD_LOAD_ERROR = 16,
    ANTHEOS_LADYBIRD_HOVERED_LINK = 17,
    ANTHEOS_LADYBIRD_TOOLTIP = 18,
    ANTHEOS_LADYBIRD_CURSOR = 19,
    ANTHEOS_LADYBIRD_PAGE_DIALOG = 20,
    ANTHEOS_LADYBIRD_CLOSE_DECISION = 21,
    ANTHEOS_LADYBIRD_FORM_PICKER = 22,      /* JSON in text, empty when dismissed. */
    ANTHEOS_LADYBIRD_NAVIGATION_ITEMS = 23, /* JSON session history targets in text. */
    ANTHEOS_LADYBIRD_PERMISSION_PROMPT = 24,
    ANTHEOS_LADYBIRD_PERMISSION_SAVED = 25,
    ANTHEOS_LADYBIRD_PERMISSION_USE = 26, /* Permission key in text, visible flag in value. */
    ANTHEOS_LADYBIRD_WEB_FULLSCREEN = 27, /* Whether the page entered element fullscreen. */
    ANTHEOS_LADYBIRD_POPUP = 28,          /* Pending popup handle in request_id, activation in value. */
    ANTHEOS_LADYBIRD_POPUP_CLOSED = 29,
    /* URL in text, initiator origin in destination, application in selection. Value 1 asks to open the
     * link, 2 reports that it cannot be opened, and 0 clears the notice. */
    ANTHEOS_LADYBIRD_EXTERNAL_URL = 30,
    /* Browser-level, so view_id is 0. request_id echoes clear_browsing_data; value 0 reports a failure. */
    ANTHEOS_LADYBIRD_BROWSING_DATA_CLEARED = 31,
    /* JSON in text while accessibility is on. Value 1 is a whole tree {"seq","nodes"}, 2 a change
     * {"base","seq","nodes","removed"}, and 3 a focus change {"focus"}. */
    ANTHEOS_LADYBIRD_ACCESSIBILITY = 32,
    /* A wheel event finished. Value 1 when the page cancelled it with preventDefault, 2 when its scrolling moved
     * a scroller along the x axis, otherwise 0. Other scrolls, and elastic overscroll, do not count, so the host
     * may still use a sideways wheel that scrolls nothing sideways for a history swipe. */
    ANTHEOS_LADYBIRD_WHEEL_RESULT = 33,
    /* Whether the page is playing audio, in value. */
    ANTHEOS_LADYBIRD_PLAYING_AUDIO = 34,
    /* The page's process ended: value 1 when it crashed, 2 when it was ended for its memory use, and 0 once a reload
     * recovers the tab. The failed URL is in text. */
    ANTHEOS_LADYBIRD_CRASHED = 35,
    /* A screenshot was saved, its path in text, with value 1; or it failed, the reason in text, with value 0. */
    ANTHEOS_LADYBIRD_SCREENSHOT = 36,
    /* What the page can be translated into, as JSON in text: {"offered","translated","items":[{"language","label",
     * "checked","download","enabled"}]}. */
    ANTHEOS_LADYBIRD_TRANSLATION = 37,
    /* Answers antheos_ladybird_discard: value 1 once the tab's state is kept and its view may close, 0 when the tab
     * stays loaded, with Ladybird's DiscardBlockers bits saying why in request_id. */
    ANTHEOS_LADYBIRD_DISCARD = 38,
    /* The Compositor shows the view's frames in a CoreAnimation context of its own, whose ID is request_id
     * (0 when it no longer does). The host shows it with a CALayerHost. macOS only. */
    ANTHEOS_LADYBIRD_REMOTE_LAYER = 39,
    /* A frame snapshot the host asked for (antheos_ladybird_request_snapshot), in the favicon pixel fields;
     * they are empty when the view had no frame. */
    ANTHEOS_LADYBIRD_SNAPSHOT = 40,
    /* The tab holding this page's source (antheos_ladybird_view_source), pending in request_id. The host adopts it
     * with antheos_ladybird_adopt_popup. */
    ANTHEOS_LADYBIRD_SOURCE_TAB = 41,
    /* The image a context menu was opened on, for antheos_ladybird_copy_context_image, in the favicon pixel
     * fields. */
    ANTHEOS_LADYBIRD_CONTEXT_IMAGE = 42,
    /* The step of a passkey ceremony the page's user must see, as JSON in text, with value 1 and the step's id in
     * request_id. A step with the same id is an update, and value 0 takes the step away. The JSON is described in
     * src/passkey/passkey_prompter.h. */
    ANTHEOS_LADYBIRD_PASSKEY = 43,
} AntheosLadybirdEventKind;

/* Permission event text is the origin and selection is the permission key.
 * Prompt value 1 is a question, 2 is an OS denial notice, and 0 clears the prompt.
 * Saved value 1 is Allow and 2 is Block. */
int32_t antheos_ladybird_reply_to_permission(AntheosLadybirdView*, uint64_t request_id, int32_t choice);
/* Replace the ordinary session's site decisions with rows of [origin, key, choice]. */
int32_t antheos_ladybird_set_permissions(AntheosLadybird*, char const* json);
int32_t antheos_ladybird_set_permission_default(AntheosLadybird*, char const* key, int32_t blocked);
/* Bind a popup opened by source to a host view id. */
int32_t antheos_ladybird_adopt_popup(AntheosLadybird*, uint64_t source, uint64_t request_id, uint64_t view_id,
                                    AntheosLadybirdView**);
int32_t antheos_ladybird_exit_web_fullscreen(AntheosLadybirdView*);
/* Starts or stops reporting the page's accessibility tree as ACCESSIBILITY events. Starting asks for
 * the whole tree again, which also recovers from a change that did not apply. */
int32_t antheos_ladybird_set_accessibility(AntheosLadybirdView*, int32_t enabled);
/* Asks the page to "press", "focus" or "scroll_into_view" an accessibility node. */
int32_t antheos_ladybird_accessibility_action(AntheosLadybirdView*, int64_t node_id, char const* action);
/* Sets the caret or selection in a text node, in Unicode character offsets. */
int32_t antheos_ladybird_accessibility_select(AntheosLadybirdView*, int64_t node_id, int32_t start, int32_t end);
/* Answers the view's current EXTERNAL_URL event; stale request ids are ignored. */
int32_t antheos_ladybird_reply_to_external_url(AntheosLadybirdView*, uint64_t request_id, int32_t open);
/* Answers a PASSKEY step: choice is the index of the option the user chose, or -1 when the user cancelled or closed
 * the step. Stale request ids are ignored. */
int32_t antheos_ladybird_reply_to_passkey(AntheosLadybirdView*, uint64_t request_id, int32_t choice);
/* Answers a PASSKEY step that asks for a PIN, in UTF-8; null when the user gave none. */
int32_t antheos_ladybird_reply_to_passkey_pin(AntheosLadybirdView*, uint64_t request_id, char const* pin);
/* Choice 0 resets a permission, 1 allows it, and 2 blocks it. */
int32_t antheos_ladybird_set_permission(AntheosLadybird*, char const* origin, char const* key, int32_t choice);
/* Private view only. Choice -1 reads; 0 resets, 1 allows, 2 blocks. A stale origin returns -1 in result. */
int32_t antheos_ladybird_private_site_permission(AntheosLadybirdView*, char const* origin, char const* key,
                                                int32_t choice, int32_t* result);

typedef enum {
    ANTHEOS_LADYBIRD_DIALOG_CLOSED = 0,
    ANTHEOS_LADYBIRD_DIALOG_ALERT = 1,
    ANTHEOS_LADYBIRD_DIALOG_CONFIRM,
    ANTHEOS_LADYBIRD_DIALOG_PROMPT,
    ANTHEOS_LADYBIRD_DIALOG_BEFORE_UNLOAD,
} AntheosLadybirdDialogKind;

typedef enum {
    ANTHEOS_LADYBIRD_DOWNLOAD_IN_PROGRESS = 1,
    ANTHEOS_LADYBIRD_DOWNLOAD_PAUSED,
    ANTHEOS_LADYBIRD_DOWNLOAD_COMPLETED,
    ANTHEOS_LADYBIRD_DOWNLOAD_CANCELLED,
    ANTHEOS_LADYBIRD_DOWNLOAD_FAILED,
} AntheosLadybirdDownloadStatus;

/* Bit flags for HISTORY events' value. */
#define ANTHEOS_LADYBIRD_HISTORY_BACK 1
#define ANTHEOS_LADYBIRD_HISTORY_FORWARD 2

typedef struct {
    AntheosLadybirdEventKind kind;
    uint64_t view_id;            /* The id the host gave the view that raised the event. */
    const char* text;            /* Borrowed until the callback returns; empty when unused. */
    int32_t value;               /* Loading state for LOADING, HISTORY_* flags for HISTORY; zero otherwise. */
    const uint8_t* favicon_rgba; /* Borrowed RGBA8 pixels for FAVICON and SNAPSHOT, null when there are none. */
    int32_t favicon_width;
    int32_t favicon_height;
    int32_t favicon_stride;
    uint64_t request_id;
    const char* selection;
    int32_t caret[4]; /* Device pixels, relative to the viewport. */
    uint64_t download_id;
    uint64_t bytes_downloaded;
    uint64_t total_bytes;
    int32_t has_total_bytes;
    AntheosLadybirdDownloadStatus download_status;
    const char* destination; /* Borrowed UTF-8 path, valid until the callback returns. */
    const char* error;       /* Borrowed UTF-8 error, valid until the callback returns. */
    uint64_t current_match_index;
    uint64_t total_match_count;
    int32_t has_total_match_count;
    int32_t width;
    int32_t height;
} AntheosLadybirdEvent;

typedef void (*AntheosLadybirdEventCallback)(void* context, const AntheosLadybirdEvent* event);

/* Returned by antheos_ladybird_frame() while the view has not presented a frame yet. */
#define ANTHEOS_LADYBIRD_NO_FRAME 1
/* Returned by antheos_ladybird_gpu_frame() while every GPU surface is still in the host's hands. Ask again after
 * antheos_ladybird_release_frames(). */
#define ANTHEOS_LADYBIRD_BUSY 2
/* The displayed frame is a CPU bitmap, not a DMA-BUF. */
#define ANTHEOS_LADYBIRD_BITMAP_FRAME 3

typedef enum {
    /* Four bytes per pixel in R, G, B, A order; alpha is always opaque (255). */
    ANTHEOS_LADYBIRD_PIXEL_FORMAT_RGBA8 = 1,
} AntheosLadybirdPixelFormat;

/* The frame on display, described in device pixels. */
typedef struct {
    int32_t width;
    int32_t height;
    int32_t stride; /* Bytes per row antheos_ladybird_copy_frame() writes: width * 4. */
    AntheosLadybirdPixelFormat format;
    double device_pixel_ratio;
    /* What changed since the last copy (the whole frame after a size change). Empty when nothing did. */
    int32_t damage_x;
    int32_t damage_y;
    int32_t damage_width;
    int32_t damage_height;
    uint64_t serial; /* Increases with every frame the view presents. */
} AntheosLadybirdFrame;

/* The frame on display, shared with the host's GPU instead of copied.
 *
 * macOS: io_surface is a borrowed IOSurfaceRef of exactly width x height pixels, the bridge's own copy of the frame,
 * which stays unchanged until antheos_ladybird_release_frames() reports a newer frame drawn.
 *
 * Linux: dmabuf_fd is a descriptor the host owns for the frame's single-plane dmabuf (DRM format dmabuf_format, at
 * dmabuf_offset with rows of dmabuf_stride bytes, laid out by dmabuf_modifier). The dmabuf is dmabuf_width x
 * dmabuf_height pixels, the size its layout was made for, and the frame is its top-left width x height corner.
 * bitmap_id names the backing store, whose dmabuf the same descriptor refers to every time it shows a frame.
 * Ladybird does not paint into the store again until antheos_ladybird_release_frames() reports this frame, or a newer
 * one, read. */
typedef struct {
    void* io_surface;
    int32_t dmabuf_fd;
    uint32_t dmabuf_offset;
    uint32_t dmabuf_stride;
    uint32_t dmabuf_format;
    uint64_t dmabuf_modifier;
    int32_t dmabuf_width;
    int32_t dmabuf_height;
    int32_t bitmap_id;
    int32_t width;
    int32_t height;
    double device_pixel_ratio;
    uint64_t serial; /* As in AntheosLadybirdFrame. */
} AntheosLadybirdGpuFrame;

typedef enum {
    ANTHEOS_LADYBIRD_MOUSE_DOWN = 1,
    ANTHEOS_LADYBIRD_MOUSE_UP = 2,
    ANTHEOS_LADYBIRD_MOUSE_MOVE = 3,
    ANTHEOS_LADYBIRD_MOUSE_LEAVE = 4,
    ANTHEOS_LADYBIRD_MOUSE_WHEEL = 5,
    ANTHEOS_LADYBIRD_MOUSE_CANCEL = 6,
} AntheosLadybirdMouseType;

/* Bit flags for buttons. */
#define ANTHEOS_LADYBIRD_BUTTON_PRIMARY 1
#define ANTHEOS_LADYBIRD_BUTTON_SECONDARY 2
#define ANTHEOS_LADYBIRD_BUTTON_MIDDLE 4
/* A mouse's back and forward buttons. Releasing one traverses the view's history unless the page
 * cancels the mouseup, as in Ladybird's own views. */
#define ANTHEOS_LADYBIRD_BUTTON_BACKWARD 8
#define ANTHEOS_LADYBIRD_BUTTON_FORWARD 16

/* Bit flags for modifiers. SUPER is Command on macOS. */
#define ANTHEOS_LADYBIRD_MOD_ALT 1
#define ANTHEOS_LADYBIRD_MOD_CTRL 2
#define ANTHEOS_LADYBIRD_MOD_SHIFT 4
#define ANTHEOS_LADYBIRD_MOD_SUPER 8

/* Where a touchpad scroll is in its gesture. Plain wheel notches have no gesture. */
typedef enum {
    ANTHEOS_LADYBIRD_WHEEL_PHASE_NONE = 0,
    ANTHEOS_LADYBIRD_WHEEL_PHASE_ONGOING = 1,  /* Fingers on the touchpad. */
    ANTHEOS_LADYBIRD_WHEEL_PHASE_MOMENTUM = 2, /* Coasting after the fingers lifted. */
    ANTHEOS_LADYBIRD_WHEEL_PHASE_ENDED = 3,    /* The fingers lifted, or the momentum stopped. */
} AntheosLadybirdWheelPhase;

typedef struct {
    AntheosLadybirdMouseType type;
    int32_t x; /* Device pixels from the view's top-left. */
    int32_t y;
    int32_t button;  /* The button that changed, for DOWN and UP. */
    int32_t buttons; /* Every button held after the event. */
    int32_t modifiers;
    /* WHEEL only: logical pixels to scroll the page by; positive scrolls toward its end (down, right). */
    double wheel_delta_x;
    double wheel_delta_y;
    int32_t wheel_precise; /* Nonzero for touchpad-like pixel deltas rather than wheel notches. */
    AntheosLadybirdWheelPhase wheel_phase;
    int32_t click_count;
} AntheosLadybirdMouseEvent;

/* A trackpad pinch, which zooms the page's visual viewport about the pointer as Ladybird's own UI does. */
typedef struct {
    int32_t x; /* Device pixels from the view's top-left. */
    int32_t y;
    int32_t modifiers;
    double scale_delta;        /* Scale by 1 + scale_delta; positive zooms in. */
    int32_t continues_gesture; /* Nonzero for every step of a pinch after its first. */
} AntheosLadybirdPinchEvent;

typedef enum {
    ANTHEOS_LADYBIRD_KEY_PRESS = 1,
    ANTHEOS_LADYBIRD_KEY_RELEASE = 2,
} AntheosLadybirdKeyType;

typedef enum {
    ANTHEOS_LADYBIRD_KEY_CHARACTER = 1, /* The key that types code_point. */
    ANTHEOS_LADYBIRD_KEY_RETURN,
    ANTHEOS_LADYBIRD_KEY_BACKSPACE,
    ANTHEOS_LADYBIRD_KEY_DELETE,
    ANTHEOS_LADYBIRD_KEY_TAB,
    ANTHEOS_LADYBIRD_KEY_ESCAPE,
    ANTHEOS_LADYBIRD_KEY_LEFT,
    ANTHEOS_LADYBIRD_KEY_RIGHT,
    ANTHEOS_LADYBIRD_KEY_UP,
    ANTHEOS_LADYBIRD_KEY_DOWN,
    ANTHEOS_LADYBIRD_KEY_HOME,
    ANTHEOS_LADYBIRD_KEY_END,
    ANTHEOS_LADYBIRD_KEY_PAGE_UP,
    ANTHEOS_LADYBIRD_KEY_PAGE_DOWN,
    ANTHEOS_LADYBIRD_KEY_INSERT,
    ANTHEOS_LADYBIRD_KEY_PRINTSCREEN,
    ANTHEOS_LADYBIRD_KEY_SCROLLLOCK,
    ANTHEOS_LADYBIRD_KEY_PAUSE,
    ANTHEOS_LADYBIRD_KEY_SHIFTLEFT,
    ANTHEOS_LADYBIRD_KEY_SHIFTRIGHT,
    ANTHEOS_LADYBIRD_KEY_CONTROLLEFT,
    ANTHEOS_LADYBIRD_KEY_CONTROLRIGHT,
    ANTHEOS_LADYBIRD_KEY_ALTLEFT,
    ANTHEOS_LADYBIRD_KEY_ALTRIGHT,
    ANTHEOS_LADYBIRD_KEY_SUPERLEFT,
    ANTHEOS_LADYBIRD_KEY_SUPERRIGHT,
    ANTHEOS_LADYBIRD_KEY_F1 = 32,
    ANTHEOS_LADYBIRD_KEY_F12 = 43,
} AntheosLadybirdKey;

typedef struct {
    AntheosLadybirdKeyType type;
    AntheosLadybirdKey key;
    int32_t modifiers;
    uint32_t code_point; /* CHARACTER only. */
    int32_t repeat;
} AntheosLadybirdKeyEvent;

/* Development and test switches as bit flags. The Rust host sets them only in debug builds, and tests set them from
 * their own environment; release builds never set them, so the bridge reads no environment variables of its own. */
#define ANTHEOS_LADYBIRD_DEV_SANDBOX_OFF 1u
#define ANTHEOS_LADYBIRD_DEV_TEST_LOCATION 2u
#define ANTHEOS_LADYBIRD_DEV_MICROPHONE_DENIED 4u
#define ANTHEOS_LADYBIRD_DEV_GPU_FRAMES 8u
/* Call before antheos_ladybird_create. */
void antheos_ladybird_set_dev_options(uint32_t options);
/* Whether the host shows frames from GPU memory (Linux: as dmabufs it reads in place, or hands to the window system),
 * as ANTHEOS_LADYBIRD_DEV_GPU_FRAMES also asks. Call before antheos_ladybird_create. */
void antheos_ladybird_request_gpu_frames(int32_t requested);
/* The DRM device (dev_t) the window system presents on, for the Compositor to paint on that GPU too. Linux only; 0 is
 * unknown. Call before antheos_ladybird_create. */
void antheos_ladybird_set_presentation_device(uint64_t device, const uint64_t* modifiers, size_t count);
/* All calls, including callbacks, run on the thread that initializes the bridge. resource_dir may be NULL to use
 * the resources Ladybird finds beside its helper processes. */
int32_t antheos_ladybird_create(const char* resource_dir, const char* profile_dir, AntheosLadybirdEventCallback callback,
                               void* context, AntheosLadybird** out_bridge);
/* An optional per-application destination override. NULL restores the operating system Downloads directory. */
int32_t antheos_ladybird_set_download_directory(AntheosLadybird* bridge, const char* path);
/* Starts an HTTP(S) URL through Ladybird's request server and returns its Ladybird-side ID. */
int32_t antheos_ladybird_start_download(AntheosLadybird* bridge, const char* url, const char* suggested_filename,
                                       uint64_t* out_download_id);
/* Starts an HTTP(S) URL to a destination the user chose, replacing any file already there. */
int32_t antheos_ladybird_start_download_to(AntheosLadybird* bridge, const char* url, const char* destination,
                                          uint64_t* out_download_id);
int32_t antheos_ladybird_cancel_download(AntheosLadybird* bridge, uint64_t download_id);
/* Cancels every in-flight download. */
int32_t antheos_ladybird_cancel_active_downloads(AntheosLadybird* bridge);
/* Pauses (pause 1) or resumes (pause 0) a download. DOWNLOAD events' value carries bit 1 for a private
 * window's download, bit 2 when it can resume, and bit 4 while it waits to retry. */
int32_t antheos_ladybird_pause_download(AntheosLadybird* bridge, uint64_t download_id, int32_t pause);
/* Before shutdown: pauses resumable downloads, which Ladybird restores next launch, and cancels the rest. */
int32_t antheos_ladybird_suspend_downloads(AntheosLadybird* bridge);
/* Creates a view; every event it raises carries view_id, which the host chooses. */
int32_t antheos_ladybird_create_view(AntheosLadybird* bridge, uint64_t view_id, AntheosLadybirdView** out_view);
/* Creates a view in the shared private session. Its cookies, storage and cache never reach disk. */
int32_t antheos_ladybird_create_private_view(AntheosLadybird*, uint64_t view_id, AntheosLadybirdView** out_view);
enum {
    ANTHEOS_LADYBIRD_CLEAR_CACHE = 1,
    ANTHEOS_LADYBIRD_CLEAR_SITE_DATA = 2,
    ANTHEOS_LADYBIRD_CLEAR_DOWNLOAD_HISTORY = 4,
};
/* Clears the selected engine data last used at or after since_ms (Unix milliseconds; negative clears all
 * time). Completion arrives as BROWSING_DATA_CLEARED with the same request id. */
int32_t antheos_ladybird_clear_browsing_data(AntheosLadybird*, int64_t since_ms, int32_t flags, uint64_t request_id);
/* Describes every Ladybird process, as Ladybird's Task Manager shows them, in a JSON array written to *out_json. Each
 * entry is {"id", "pid", "kind", "private", "title", "site", "owner", "cpu", "memory", "spare", "tabs", "frames"}:
 * "id" is the process's child ID, which never names another process, "kind" its process name, "site" the site it
 * works for (empty for none), "owner" the child ID of the process it works for (null for none), "memory" bytes, and
 * "cpu" percent of one core. "tabs" are [{"view", "title"}] with the host's view id, or 0 for a view Antheos does not
 * own, and "frames" are [{"name", "url", "sandboxed"}]. Free the string with antheos_ladybird_free_string(). */
int32_t antheos_ladybird_processes(AntheosLadybird*, char** out_json);
/* Ends the process with this child ID; a process that is already gone counts as ended. */
int32_t antheos_ladybird_end_process(AntheosLadybird*, uint64_t child_id);
void antheos_ladybird_free_string(char*);
/* Replaces the autoplay default and site exceptions. Policies are 0 allow, 1 block audio, 2 block all;
 * json is an array of [origin, policy] rows. */
int32_t antheos_ladybird_set_autoplay(AntheosLadybird*, int32_t default_policy, char const* json);
/* Turns force dark mode on or off: pages without a dark theme of their own are darkened. */
int32_t antheos_ladybird_set_force_dark(AntheosLadybird*, int32_t enabled, char const* site_overrides_json);
int32_t antheos_ladybird_set_private_force_dark(AntheosLadybird*, int32_t enabled, char const* site_overrides_json);
/* Turns the content blocker on or off. Filter lists refresh while it is on, so turning it on fetches them. json is an
 * array of built-in list identifiers to enable; other built-in lists are disabled. Custom subscriptions keep their
 * enabled state. Enabling a list while the blocker is on fetches it straight away. */
int32_t antheos_ladybird_set_content_blocking(AntheosLadybird*, int32_t enabled, char const* json);
/* Adds and immediately downloads an HTTP(S) filter subscription. */
int32_t antheos_ladybird_add_content_blocker_subscription(AntheosLadybird*, char const* url);
/* Reads user-added filter list identifiers, names, and subscription URLs as a JSON array. */
int32_t antheos_ladybird_content_blocker_lists(AntheosLadybird*, char** out_json);
/* Removes a user-added subscription or local list and its managed list file. */
int32_t antheos_ladybird_remove_content_blocker_list(AntheosLadybird*, char const* identifier);
/* Imports a local filter list into Ladybird's managed profile storage. */
int32_t antheos_ladybird_import_content_blocker_list(AntheosLadybird*, char const* name, char const* contents);
/* Replaces the custom adblock rules applied to every page. */
int32_t antheos_ladybird_set_custom_content_blocker_filters(AntheosLadybird*, char const* filters);
/* Starts a fresh private session. Fails while any private view is open. */
int32_t antheos_ladybird_reset_private_session(AntheosLadybird*);
/* Sets the maximum frame rate reported to pages and used by Ladybird's compositor. */
int32_t antheos_ladybird_set_display_refresh_rate(AntheosLadybirdView* view, double refresh_rate);
/* A display ID of zero uses timer-based pacing. */
int32_t antheos_ladybird_set_display_metadata(AntheosLadybirdView* view, uint32_t display_id, double refresh_rate);
int32_t antheos_ladybird_load(AntheosLadybirdView* view, const char* url);
int32_t antheos_ladybird_navigation_items(AntheosLadybirdView* view, int32_t direction);
int32_t antheos_ladybird_traverse_to_step(AntheosLadybirdView* view, int32_t step);
int32_t antheos_ladybird_reload(AntheosLadybirdView* view);
int32_t antheos_ladybird_reload_bypassing_cache(AntheosLadybirdView* view);
/* Opens the page's highlighted source in a new tab, reported as an ANTHEOS_LADYBIRD_POPUP. */
int32_t antheos_ladybird_view_source(AntheosLadybirdView* view);
int32_t antheos_ladybird_set_zoom(AntheosLadybirdView* view, double zoom);
int32_t antheos_ladybird_stop_loading(AntheosLadybirdView* view);
/* Moves through the view's session history: -1 goes back, 1 forward. */
int32_t antheos_ladybird_traverse_history(AntheosLadybirdView* view, int32_t delta);
/* Whether the view is on screen. Hidden views stop painting and pages see document.hidden. */
int32_t antheos_ladybird_set_visible(AntheosLadybirdView* view, int32_t visible);
/* Sets the viewport in device pixels and the device pixel ratio (display scale) it is laid out at. */
int32_t antheos_ladybird_resize(AntheosLadybirdView* view, int32_t width, int32_t height, double device_pixel_ratio);
/* Describes the frame on display, or returns ANTHEOS_LADYBIRD_NO_FRAME. */
int32_t antheos_ladybird_frame(AntheosLadybirdView* view, AntheosLadybirdFrame* out_frame);
/* Copies the frame on display into rgba, which holds exactly stride * height bytes of the frame
 * antheos_ladybird_frame() last described, and clears its damage. The copy is the caller's; no Ladybird memory
 * outlives this call. */
int32_t antheos_ladybird_copy_frame(AntheosLadybirdView* view, uint8_t* rgba, size_t length);
/* Whether this build can share frames with the host's GPU: macOS always, Linux when Ladybird was built with Vulkan
 * dmabuf images and Vulkan starts on this machine. Antheos shows frames through the CPU otherwise. */
int32_t antheos_ladybird_gpu_frames_supported(void);
/* Makes antheos_ladybird_gpu_frame() available for the view (macOS and Linux): frames are shared with the host's GPU
 * and sampled in place, with no CPU copy. */
int32_t antheos_ladybird_set_gpu_frames(AntheosLadybirdView* view, int32_t enabled);
/* Whether the Compositor shows the view's frames itself, in a remote layer (REMOTE_LAYER events), rather than
 * handing them to the host. macOS only. */
int32_t antheos_ladybird_set_remote_layer(AntheosLadybirdView* view, int32_t enabled);
/* Asks for the frame on display, at its full size, as a SNAPSHOT event. */
int32_t antheos_ladybird_request_snapshot(AntheosLadybirdView* view);
/* Returns a GPU frame or a status: NO_FRAME, BUSY, or BITMAP_FRAME (read with copy_frame). */
int32_t antheos_ladybird_gpu_frame(AntheosLadybirdView* view, AntheosLadybirdGpuFrame* out_frame);
/* Reports the newest frame serial the host's GPU has finished with (macOS: drawn; Linux: read), freeing the surfaces
 * of older frames. */
int32_t antheos_ladybird_release_frames(AntheosLadybirdView* view, uint64_t completed_serial);
int32_t antheos_ladybird_mouse_event(AntheosLadybirdView* view, const AntheosLadybirdMouseEvent* event);
int32_t antheos_ladybird_pinch_event(AntheosLadybirdView* view, const AntheosLadybirdPinchEvent* event);
typedef enum {
    ANTHEOS_EDIT_COPY,
    ANTHEOS_EDIT_CUT,
    ANTHEOS_EDIT_PASTE,
    ANTHEOS_EDIT_SELECT_ALL,
    ANTHEOS_EDIT_MARK,
    ANTHEOS_EDIT_COMMIT,
} AntheosEdit;
int32_t antheos_ladybird_edit(AntheosLadybirdView*, AntheosEdit, const uint8_t* text, size_t length);
int32_t antheos_ladybird_discard_prepared(AntheosLadybirdView*, uint64_t request);
int32_t antheos_ladybird_load_prepared(AntheosLadybirdView*, uint64_t source, uint64_t request);
int32_t antheos_ladybird_open_context_target(AntheosLadybirdView*, uint64_t request, int32_t new_tab);
/* Keeps the link a context menu was opened on as a prepared navigation under the menu's request, for
 * antheos_ladybird_load_prepared to load in another view. */
int32_t antheos_ladybird_prepare_context_target(AntheosLadybirdView*, uint64_t request);
/* Opens the link a context menu was opened on in Peek, as a Shift click on it would. */
int32_t antheos_ladybird_peek_context_target(AntheosLadybirdView*, uint64_t request);
/* Raises ANTHEOS_LADYBIRD_CONTEXT_IMAGE with the image the context menu `request` was opened on. A menu
 * whose CONTEXT_MENU value has bit 128 set has one. */
int32_t antheos_ladybird_copy_context_image(AntheosLadybirdView*, uint64_t request);
/* Applies a media context menu action to the media the menu was opened on. */
typedef enum {
    ANTHEOS_LADYBIRD_MEDIA_TOGGLE_PLAY = 1,
    ANTHEOS_LADYBIRD_MEDIA_TOGGLE_MUTE = 2,
    ANTHEOS_LADYBIRD_MEDIA_TOGGLE_PICTURE_IN_PICTURE = 3,
} AntheosLadybirdMediaAction;
int32_t antheos_ladybird_media_action(AntheosLadybirdView*, int32_t action);
/* Mutes or unmutes every page of the view, including pages it loads later. */
int32_t antheos_ladybird_set_muted(AntheosLadybirdView*, int32_t muted);
/* Searches case-insensitively, highlights all matches, and reports the request ID with the result. */
int32_t antheos_ladybird_find(AntheosLadybirdView*, const char* query, uint64_t request_id);
int32_t antheos_ladybird_find_next(AntheosLadybirdView*, uint64_t request_id);
int32_t antheos_ladybird_find_previous(AntheosLadybirdView*, uint64_t request_id);
/* PAGE_DIALOG events carry the dialog kind in value and prompt default in selection. */
int32_t antheos_ladybird_reply_to_dialog(AntheosLadybirdView*, uint64_t request_id, int32_t accepted,
                                        const uint8_t* response, size_t response_size);
/* A null response cancels. File paths use the platform filesystem encoding, separated by NUL bytes. */
int32_t antheos_ladybird_reply_to_picker(AntheosLadybirdView*, uint64_t request_id, const uint8_t* response,
                                        size_t response_size);
int32_t antheos_ladybird_preflight_close(AntheosLadybirdView*);
int32_t antheos_ladybird_find_end(AntheosLadybirdView*);
/* Reads the current webpage selection and returns it asynchronously with the request ID. */
int32_t antheos_ladybird_selected_text(AntheosLadybirdView*, uint64_t request_id);
/* Saves a PNG of the visible page, or of the whole page when full is nonzero, to the download directory. */
int32_t antheos_ladybird_take_screenshot(AntheosLadybirdView*, int32_t full);
/* Asks to put a hidden tab to sleep. Ladybird has its pages save their state, then answers with
 * ANTHEOS_LADYBIRD_DISCARD. With force nonzero, only a visible tab stays loaded: a tab Ladybird would keep, such as one
 * playing audio, sleeps too and keeps its history but not its sessionStorage. Once accepted, the host destroys the
 * view. */
int32_t antheos_ladybird_discard(AntheosLadybirdView*, int32_t memory_pressure, int32_t force);
/* Gives a new view with the sleeping tab's ID the history and state it had. Returns 1 when restored, 0 when there is
 * nothing to restore, and the host loads the page itself. */
int32_t antheos_ladybird_restore_discarded(AntheosLadybirdView*);
/* Forgets what a sleeping tab had, when it closes without waking. */
void antheos_ladybird_forget_discarded(uint64_t view_id);
/* Translates the page into language, or downloads what that needs when download is nonzero. An empty language shows
 * the page as it was. */
int32_t antheos_ladybird_translate(AntheosLadybirdView*, char const* language, int32_t download);
int32_t antheos_ladybird_key_event(AntheosLadybirdView* view, const AntheosLadybirdKeyEvent* event);
int32_t antheos_ladybird_set_focus(AntheosLadybirdView* view, int32_t focused);
/* Sets the colour scheme every page sees through prefers-color-scheme: nonzero for dark, zero for light. It is
 * Ladybird's website colour scheme setting, kept in the profile, so pages created later start in it too. */
int32_t antheos_ladybird_set_color_scheme(AntheosLadybird* bridge, int32_t dark);
/* The page text selection colour, as 0xAARRGGBB, for light and dark pages: open views now and later ones. */
int32_t antheos_ladybird_set_selection_colors(AntheosLadybird* bridge, uint32_t light, uint32_t dark);
/* Polls available Ladybird work without waiting; call regularly from the host event loop. */
int32_t antheos_ladybird_pump(AntheosLadybird* bridge);
/* Runs Ladybird work, blocking until there is some or timeout_us passes; a negative timeout waits until woken. For a
 * host that gives Ladybird a thread of its own. */
int32_t antheos_ladybird_wait(AntheosLadybird* bridge, int32_t timeout_us);
/* Wakes antheos_ladybird_wait from any thread. Create it on the bridge's thread; it stays safe to wake and destroy from
 * any thread, also after the bridge is gone. */
AntheosLadybirdWaker* antheos_ladybird_create_waker(AntheosLadybird* bridge);
void antheos_ladybird_wake(AntheosLadybirdWaker* waker);
void antheos_ladybird_destroy_waker(AntheosLadybirdWaker* waker);
void antheos_ladybird_destroy_view(AntheosLadybirdView* view);
void antheos_ladybird_destroy(AntheosLadybird* bridge);
const char* antheos_ladybird_last_error(void);

#ifdef __cplusplus
}
#endif
#endif
