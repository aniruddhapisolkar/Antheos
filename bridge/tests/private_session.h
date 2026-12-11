#pragma once

#include <antheos_ladybird.h>

extern "C" int32_t antheos_ladybird_test_create_private_view(AntheosLadybird*, uint64_t, AntheosLadybirdView**);
extern "C" int32_t antheos_ladybird_test_reset_private_session(AntheosLadybird*);
extern "C" int32_t antheos_ladybird_test_start_private_download(AntheosLadybirdView*, char const* url,
                                                                char const* filename);
extern "C" uint64_t antheos_ladybird_test_private_request_servers(AntheosLadybird*);
