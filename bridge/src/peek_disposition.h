#pragma once

#include <LibWebCommon/HTML/ActivateTab.h>

namespace Antheos {

// Private to Antheos's build of LibWebView. This value never crosses Ladybird IPC.
inline constexpr auto peek_disposition = static_cast<Web::HTML::ActivateTab>(2);

} // namespace Antheos
