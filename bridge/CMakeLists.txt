# Included through CMAKE_PROJECT_ladybird_INCLUDE. Defer target creation until
# Ladybird has declared its libraries, while keeping Ladybird the top-level
# project for its Rust rules and helper-process paths.
set(ANTHEOS_BRIDGE_DIR "${CMAKE_CURRENT_LIST_DIR}")

include("${ANTHEOS_BRIDGE_DIR}/Peek.cmake")

function(antheos_add_ladybird_bridge)
    antheos_patch_ladybird(peek
        Libraries/LibWeb/DOM/Element.cpp
        Libraries/LibWeb/Page/EventHandler.cpp
        Libraries/LibWebView/WebContentPage.cpp
        Libraries/LibWebView/ViewImplementation.h)
    antheos_patch_ladybird(color-picker-cancel Libraries/LibWeb/HTML/HTMLInputElement.cpp)
    antheos_patch_ladybird(file-picker-document Libraries/LibWeb/Page/Page.cpp)
    antheos_patch_ladybird(external-url-host Libraries/LibWebView/ViewImplementation.cpp)
    antheos_patch_ladybird(audio-output Libraries/LibWebView/HelperProcess.cpp)
    if(APPLE)
        antheos_patch_ladybird(passkey-keychain Libraries/LibWebView/PlatformAuthenticatorBackendMacOS.mm)
        set_source_files_properties(
            "${CMAKE_BINARY_DIR}/antheos-passkey-keychain/compiled/Libraries/LibWebView/PlatformAuthenticatorBackendMacOS.mm"
            TARGET_DIRECTORY LibWebView PROPERTIES COMPILE_FLAGS "-fobjc-arc")
    endif()
    # Tells the host whether a wheel event scrolled sideways, so a sideways swipe over a scroller does not go back.
    antheos_patch_ladybird(wheel-scroll-result
        Libraries/LibWebCommon/Page/EventResult.h
        Libraries/LibWeb/HTML/EventLoop/EventLoop.cpp
        Libraries/LibWeb/HTML/LocalNavigable.cpp
        Libraries/LibWeb/HTML/LocalNavigable.h)
    antheos_patch_ladybird(disable-reporting
        Libraries/LibWebView/ReportSubmission.cpp
        Libraries/LibWebView/Settings.h)
    # Reports name the Antheos version that sent them.
    file(STRINGS "${ANTHEOS_BRIDGE_DIR}/../Cargo.toml" antheos_version_line REGEX "^version = " LIMIT_COUNT 1)
    string(REGEX REPLACE "^version = \"([^\"]+)\".*" "\\1" antheos_version "${antheos_version_line}")
    target_compile_definitions(LibWebView PRIVATE "ANTHEOS_APPLICATION_VERSION=\"${antheos_version}\"")
    target_include_directories(LibWebView PRIVATE "${ANTHEOS_BRIDGE_DIR}/src")
    antheos_patch_ladybird(private-request-servers
        Libraries/LibWebView/Application.cpp
        Libraries/LibWebView/RequestServerManager.cpp
        Libraries/LibWebView/RequestServerManager.h)
    antheos_patch_ladybird_ipc(accessibility-text-selection-ipc Services/WebContent/WebContentServer.ipc)
    antheos_patch_ladybird(accessibility-text-selection
        Services/WebContent/ConnectionFromClient.cpp
        Services/WebContent/ConnectionFromClient.h)
    if(TARGET harfbuzz AND ANTHEOS_VCPKG_PREFIX)
        # The installed vcpkg config incorrectly publishes `//include/harfbuzz`.
        set_property(TARGET harfbuzz PROPERTY INTERFACE_INCLUDE_DIRECTORIES
            "${ANTHEOS_VCPKG_PREFIX}/include/harfbuzz")
    endif()

    if(ANTHEOS_VCPKG_PREFIX)
        foreach(helper IN LISTS ladybird_helper_processes)
            if(TARGET ${helper})
                target_link_options(${helper} PRIVATE
                    "-Wl,-rpath,${CMAKE_BINARY_DIR}/lib"
                    "-Wl,-rpath,${ANTHEOS_VCPKG_PREFIX}/lib")
            endif()
        endforeach()
    endif()

    add_library(antheos_ladybird SHARED
        "${ANTHEOS_BRIDGE_DIR}/src/bridge.cpp"
        "${ANTHEOS_BRIDGE_DIR}/src/passkey/passkey_prompter.cpp")
    if(TARGET ladybird_build_resource_files)
        # Ladybird's UI target stages the pages, templates, PDF.js viewer and fonts that the helper processes load. Build
        # that step with the bridge, so a clean build has the resources it needs.
        add_dependencies(antheos_ladybird ladybird_build_resource_files)
    endif()
    if(APPLE)
        set(objc_sources
            "${ANTHEOS_BRIDGE_DIR}/src/notification_backend_macos.mm"
            "${ANTHEOS_BRIDGE_DIR}/src/external_url_handler_macos.mm"
            "${ANTHEOS_BRIDGE_DIR}/src/spell_checker_macos.mm"
            "${ANTHEOS_BRIDGE_DIR}/src/frame_blitter_macos.mm"
            "${ANTHEOS_BRIDGE_DIR}/src/picture_in_picture_macos.mm"
            "${ANTHEOS_BRIDGE_DIR}/src/media_controls_macos.mm"
            "${LADYBIRD_SOURCE_DIR}/UI/Qt/CaptureAuthorizerMacOS.mm")
        # Ladybird's macOS translator reaches Apple's Translation framework through its Swift library, which Ladybird's
        # UI builds only with Swift and a recent enough SDK. Without it, pages are not offered translation.
        if(TARGET ladybird_translation_service)
            list(APPEND objc_sources
                "${LADYBIRD_SOURCE_DIR}/UI/Qt/TranslatorMac.mm"
                "${LADYBIRD_SOURCE_DIR}/UI/Qt/Conversions.mm")
            target_link_libraries(antheos_ladybird PRIVATE ladybird_translation_service "-framework NaturalLanguage")
            target_link_options(antheos_ladybird PRIVATE "LINKER:-weak_framework,Translation")
            target_compile_definitions(antheos_ladybird PRIVATE ANTHEOS_HAS_TRANSLATOR)
        endif()
        target_sources(antheos_ladybird PRIVATE ${objc_sources})
        set_source_files_properties(${objc_sources} PROPERTIES COMPILE_FLAGS "-fobjc-arc")
        target_link_libraries(antheos_ladybird PRIVATE
            "-framework AVFoundation" "-framework CoreServices" "-framework UserNotifications" "-framework Cocoa"
            "-framework MediaPlayer" "-framework QuartzCore" "-framework Metal" "-framework IOSurface")
    elseif(LINUX)
        find_package(PkgConfig REQUIRED)
        pkg_check_modules(ANTHEOS_GIO REQUIRED IMPORTED_TARGET gio-2.0)
        target_sources(antheos_ladybird PRIVATE "${ANTHEOS_BRIDGE_DIR}/src/external_url_handler_linux.cpp")
        target_link_libraries(antheos_ladybird PRIVATE PkgConfig::ANTHEOS_GIO)
        # The GPU the window system presents on, for the Compositor to paint on.
        if(USE_VULKAN_DMABUF_IMAGES)
            target_sources(antheos_ladybird PRIVATE "${ANTHEOS_BRIDGE_DIR}/src/presentation_gpu_linux.cpp")
            target_link_libraries(antheos_ladybird PRIVATE Vulkan::Vulkan)
        endif()
    endif()
    target_compile_features(antheos_ladybird PRIVATE cxx_std_20)
    target_include_directories(antheos_ladybird PUBLIC "${ANTHEOS_BRIDGE_DIR}/include")
    target_compile_definitions(antheos_ladybird PRIVATE
        "ANTHEOS_LADYBIRD_HELPER_DIR=\"$<TARGET_FILE_DIR:WebContent>\"")
    if(ANTHEOS_VCPKG_PREFIX)
        set_property(TARGET antheos_ladybird APPEND PROPERTY BUILD_RPATH "${ANTHEOS_VCPKG_PREFIX}/lib")
        target_link_options(antheos_ladybird PRIVATE "-Wl,-rpath,${ANTHEOS_VCPKG_PREFIX}/lib")
    endif()
    get_target_property(patched_headers LibWebView ANTHEOS_PATCHED_INCLUDE_DIRS)
    get_target_property(patched_common_headers LibWebCommon ANTHEOS_PATCHED_INCLUDE_DIRS)
    list(APPEND patched_headers ${patched_common_headers})
    target_include_directories(antheos_ladybird SYSTEM BEFORE PRIVATE ${patched_headers})
    target_include_directories(antheos_ladybird SYSTEM PRIVATE
        "${LADYBIRD_SOURCE_DIR}"
        "${LADYBIRD_SOURCE_DIR}/Libraries"
        "${LADYBIRD_SOURCE_DIR}/Services"
        "${CMAKE_BINARY_DIR}"
        "${CMAKE_BINARY_DIR}/Libraries"
        "${CMAKE_BINARY_DIR}/Services"
    )
    target_link_libraries(antheos_ladybird PRIVATE AK LibWebView LibWebCommon LibCore LibFileSystem LibGfx LibHTTP LibIPC LibURL LibUnicode)

    if(CMAKE_CXX_COMPILER_ID MATCHES "Clang|GNU")
        target_compile_options(antheos_ladybird PRIVATE -Wall -Wextra -Wpedantic)
    endif()
    if(CMAKE_CXX_COMPILER_ID MATCHES "Clang")
        # Ladybird's application declaration macro expands AK::TRY's GNU statement expression.
        target_compile_options(antheos_ladybird PRIVATE -Wno-gnu-statement-expression-from-macro-expansion)
    endif()

    if(ANTHEOS_BUILD_SMOKE_TESTS)
        target_compile_definitions(antheos_ladybird PRIVATE ANTHEOS_BUILD_SMOKE_TESTS)
        add_executable(antheos_ladybird_smoke "${ANTHEOS_BRIDGE_DIR}/tests/smoke.cpp")
        target_compile_features(antheos_ladybird_smoke PRIVATE cxx_std_20)
        target_link_libraries(antheos_ladybird_smoke PRIVATE antheos_ladybird)
        if(ANTHEOS_VCPKG_PREFIX)
            set_property(TARGET antheos_ladybird_smoke APPEND PROPERTY BUILD_RPATH "${ANTHEOS_VCPKG_PREFIX}/lib")
            target_link_options(antheos_ladybird_smoke PRIVATE "-Wl,-rpath,${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()
        add_test(NAME antheos_ladybird_smoke
            COMMAND antheos_ladybird_smoke
                "${LADYBIRD_SOURCE_DIR}/Base/res"
                "${CMAKE_BINARY_DIR}/antheos-smoke-profile"
                "${ANTHEOS_BRIDGE_DIR}/tests/smoke.html"
        )
        add_test(NAME antheos_ladybird_form_pickers
            COMMAND antheos_ladybird_smoke
                "${LADYBIRD_SOURCE_DIR}/Base/res"
                "${CMAKE_BINARY_DIR}/antheos-picker-smoke-profile"
                "${ANTHEOS_BRIDGE_DIR}/tests/smoke.html"
                --form-pickers
        )
        if(APPLE)
            set_tests_properties(antheos_ladybird_smoke antheos_ladybird_form_pickers PROPERTIES
                ENVIRONMENT "DYLD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        elseif(UNIX)
            set_tests_properties(antheos_ladybird_smoke antheos_ladybird_form_pickers PROPERTIES
                ENVIRONMENT "LD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()

        add_executable(antheos_ladybird_download_smoke "${ANTHEOS_BRIDGE_DIR}/tests/download_smoke.cpp")
        target_compile_features(antheos_ladybird_download_smoke PRIVATE cxx_std_20)
        target_link_libraries(antheos_ladybird_download_smoke PRIVATE antheos_ladybird)
        if(ANTHEOS_VCPKG_PREFIX)
            set_property(TARGET antheos_ladybird_download_smoke APPEND PROPERTY BUILD_RPATH "${ANTHEOS_VCPKG_PREFIX}/lib")
            target_link_options(antheos_ladybird_download_smoke PRIVATE "-Wl,-rpath,${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()
        add_test(NAME antheos_ladybird_download_smoke
            COMMAND antheos_ladybird_download_smoke
                "${LADYBIRD_SOURCE_DIR}/Base/res"
                "${CMAKE_BINARY_DIR}/antheos-download-smoke"
        )
        if(APPLE)
            set_tests_properties(antheos_ladybird_download_smoke PROPERTIES
                ENVIRONMENT "DYLD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        elseif(UNIX)
            set_tests_properties(antheos_ladybird_download_smoke PROPERTIES
                ENVIRONMENT "LD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()

        if(APPLE)
            add_executable(antheos_ladybird_picture_in_picture "${ANTHEOS_BRIDGE_DIR}/tests/picture_in_picture.cpp")
            target_compile_features(antheos_ladybird_picture_in_picture PRIVATE cxx_std_20)
            target_link_libraries(antheos_ladybird_picture_in_picture PRIVATE antheos_ladybird)
            if(ANTHEOS_VCPKG_PREFIX)
                set_property(TARGET antheos_ladybird_picture_in_picture APPEND PROPERTY BUILD_RPATH "${ANTHEOS_VCPKG_PREFIX}/lib")
                target_link_options(antheos_ladybird_picture_in_picture PRIVATE "-Wl,-rpath,${ANTHEOS_VCPKG_PREFIX}/lib")
            endif()
            add_test(NAME antheos_ladybird_picture_in_picture
                COMMAND antheos_ladybird_picture_in_picture
                    "${LADYBIRD_SOURCE_DIR}/Base/res"
                    "${CMAKE_BINARY_DIR}/antheos-picture-in-picture-profile"
                    "${ANTHEOS_BRIDGE_DIR}/tests/picture_in_picture.html"
                    "${LADYBIRD_SOURCE_DIR}/Tests/LibMedia/vp9_in_webm.webm"
            )
            set_tests_properties(antheos_ladybird_picture_in_picture PROPERTIES
                ENVIRONMENT "DYLD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()

        add_executable(antheos_ladybird_passkey_prompter
            "${ANTHEOS_BRIDGE_DIR}/tests/passkey_prompter.cpp"
            "${ANTHEOS_BRIDGE_DIR}/src/passkey/passkey_prompter.cpp")
        target_compile_features(antheos_ladybird_passkey_prompter PRIVATE cxx_std_20)
        target_include_directories(antheos_ladybird_passkey_prompter SYSTEM BEFORE PRIVATE ${patched_headers})
        target_include_directories(antheos_ladybird_passkey_prompter SYSTEM PRIVATE
            "${LADYBIRD_SOURCE_DIR}" "${LADYBIRD_SOURCE_DIR}/Libraries" "${LADYBIRD_SOURCE_DIR}/Services"
            "${CMAKE_BINARY_DIR}" "${CMAKE_BINARY_DIR}/Libraries" "${CMAKE_BINARY_DIR}/Services")
        target_link_libraries(antheos_ladybird_passkey_prompter PRIVATE antheos_ladybird AK LibWebView LibWebCommon LibCore LibURL)
        if(ANTHEOS_VCPKG_PREFIX)
            set_property(TARGET antheos_ladybird_passkey_prompter APPEND PROPERTY BUILD_RPATH "${ANTHEOS_VCPKG_PREFIX}/lib")
            target_link_options(antheos_ladybird_passkey_prompter PRIVATE "-Wl,-rpath,${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()
        add_test(NAME antheos_ladybird_passkey_prompter
            COMMAND antheos_ladybird_passkey_prompter
                "${LADYBIRD_SOURCE_DIR}/Base/res"
                "${CMAKE_BINARY_DIR}/antheos-passkey-prompter-profile"
        )
        if(APPLE)
            set_tests_properties(antheos_ladybird_passkey_prompter PROPERTIES
                ENVIRONMENT "DYLD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        elseif(UNIX)
            set_tests_properties(antheos_ladybird_passkey_prompter PROPERTIES
                ENVIRONMENT "LD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()

        add_executable(antheos_ladybird_engine_features "${ANTHEOS_BRIDGE_DIR}/tests/engine_features.cpp")
        target_compile_features(antheos_ladybird_engine_features PRIVATE cxx_std_20)
        target_link_libraries(antheos_ladybird_engine_features PRIVATE antheos_ladybird AK LibWebView LibWebCommon LibURL)
        if(ANTHEOS_VCPKG_PREFIX)
            set_property(TARGET antheos_ladybird_engine_features APPEND PROPERTY BUILD_RPATH "${ANTHEOS_VCPKG_PREFIX}/lib")
            target_link_options(antheos_ladybird_engine_features PRIVATE "-Wl,-rpath,${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()
        add_test(NAME antheos_ladybird_engine_features
            COMMAND antheos_ladybird_engine_features
                "${LADYBIRD_SOURCE_DIR}/Base/res"
                "${CMAKE_BINARY_DIR}/antheos-engine-features-profile"
                "${ANTHEOS_BRIDGE_DIR}/tests/sample.pdf"
        )
        if(APPLE)
            set_tests_properties(antheos_ladybird_engine_features PROPERTIES
                ENVIRONMENT "DYLD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        elseif(UNIX)
            set_tests_properties(antheos_ladybird_engine_features PROPERTIES
                ENVIRONMENT "LD_LIBRARY_PATH=${CMAKE_BINARY_DIR}/lib:${ANTHEOS_VCPKG_PREFIX}/lib")
        endif()

    endif()

    # After every patch is applied, so every patched header directory is known.
    antheos_prefer_patched_headers()
endfunction()

cmake_language(DEFER DIRECTORY "${CMAKE_BINARY_DIR}" CALL antheos_add_ladybird_bridge)
