//! Pure-Rust resource filter for GhostTV memory-saver mode on supported watch pages.
//!
//! Only blocks known telemetry/ad-tracking requests and hidden recommendation images
//! while `pure_mode` and `memory_saver` are both enabled on a recognized video watch page.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    Image,
    FetchOrXhr,
    Ping,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WatchSite<'a> {
    Bilibili,
    YouTube { video_id: Option<&'a str> },
    Twitch,
    Douyu,
    Huya,
    Douyin,
    Kick,
    Jellyfin,
    Plex,
}

struct ParsedUrl<'a> {
    host: &'a str,
    port: Option<&'a str>,
    path: &'a str,
    query: &'a str,
    fragment: &'a str,
}

const BILIBILI_EXCLUDED_HOSTS: &[&str] = &[
    "space.bilibili.com",
    "passport.bilibili.com",
    "search.bilibili.com",
    "account.bilibili.com",
];
const BILIBILI_EXCLUDED_PATHS: &[&str] = &["/search", "/account", "/correspond", "/blackboard"];

const TWITCH_EXCLUDED_SEGMENTS: &[&str] = &[
    "directory",
    "downloads",
    "settings",
    "search",
    "inventory",
    "drops",
    "subscriptions",
    "wallet",
    "turbo",
    "p",
    "jobs",
    "login",
    "signup",
];

const HUYA_EXCLUDED_SEGMENTS: &[&str] = &[
    "g", "l", "v", "search", "video", "download", "myfollow", "rank", "cache", "zt", "match",
    "live", "i", "about", "help", "login", "register", "udb", "pc", "app", "api", "static",
    "images",
];

const KICK_EXCLUDED_SEGMENTS: &[&str] = &[
    "browse",
    "categories",
    "search",
    "following",
    "subscriptions",
    "settings",
    "dashboard",
    "terms",
    "privacy",
    "community-guidelines",
    "help",
    "about",
    "careers",
    "login",
    "signup",
    "drops",
    "clips",
    "mobile",
];

const PROTECTED_HOSTS: &[&str] = &[
    "passport.bilibili.com",
    "accounts.google.com",
    "id.twitch.tv",
    "challenges.cloudflare.com",
    "hcaptcha.com",
    "recaptcha.net",
    "geetest.com",
    "gstatic.com",
    "googlevideo.com",
    "usher.ttvnw.net",
    "comment.bilibili.com",
    "s1.hdslb.com",
];

const TRACKER_HOSTS: &[&str] = &[
    "data.bilibili.com",
    "cm.bilibili.com",
    "google-analytics.com",
    "doubleclick.net",
    "googlesyndication.com",
    "spade.twitch.tv",
    "countess.twitch.tv",
];

/// Returns `true` if `resource_url` may be safely dropped for the given watch page.
pub fn should_block_resource(
    page_url: &str,
    resource_url: &str,
    kind: ResourceKind,
    pure_mode: bool,
    memory_saver: bool,
) -> bool {
    if !pure_mode || !memory_saver {
        return false;
    }

    let Some(page) = parse_http_url(page_url) else {
        return false;
    };
    let Some(site) = classify_watch_page(&page) else {
        return false;
    };
    let Some(res) = parse_http_url(resource_url) else {
        return false;
    };

    if is_protected_resource(&res) {
        return false;
    }
    if is_tracker_resource(&res) {
        return true;
    }
    if kind == ResourceKind::Image {
        return is_blocked_watch_image(site, &res);
    }

    false
}

fn parse_http_url(raw: &str) -> Option<ParsedUrl<'_>> {
    let trimmed = raw.trim();
    let rest = strip_prefix_ci(trimmed, "https://").or_else(|| strip_prefix_ci(trimmed, "http://"))?;
    if rest.is_empty() || rest.bytes().any(|b| b <= 0x20 || b == 0x7F) {
        return None;
    }

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('\\') {
        return None;
    }

    let host_port = authority
        .rsplit_once('@')
        .map(|(_, hp)| hp)
        .unwrap_or(authority);
    let (raw_host, port, is_ipv6) = strip_optional_port(host_port)?;
    let host = normalize_host(raw_host, is_ipv6)?;

    let tail = &rest[authority_end..];
    let (without_frag, fragment) = match tail.find('#') {
        Some(idx) => (&tail[..idx], &tail[idx..]),
        None => (tail, ""),
    };
    let (path, query) = if let Some(after_q) = without_frag.strip_prefix('?') {
        ("/", after_q)
    } else if let Some((p, q)) = without_frag.split_once('?') {
        (if p.is_empty() { "/" } else { p }, q)
    } else if without_frag.is_empty() {
        ("/", "")
    } else {
        (without_frag, "")
    };

    Some(ParsedUrl {
        host,
        port,
        path,
        query,
        fragment,
    })
}

fn strip_optional_port(host_port: &str) -> Option<(&str, Option<&str>, bool)> {
    if host_port.is_empty() {
        return None;
    }
    if let Some(bracket_rest) = host_port.strip_prefix('[') {
        let close = bracket_rest.find(']')?;
        let inner = &bracket_rest[..close];
        if inner.is_empty() {
            return None;
        }
        let after = &bracket_rest[close + 1..];
        let port = if let Some(p) = after.strip_prefix(':') {
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            Some(p)
        } else if after.is_empty() {
            None
        } else {
            return None;
        };
        return Some((inner, port, true));
    }
    if let Some((host, port)) = host_port.rsplit_once(':') {
        if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        return Some((host, Some(port), false));
    }
    Some((host_port, None, false))
}

fn normalize_host(raw_host: &str, is_ipv6: bool) -> Option<&str> {
    let host = raw_host.strip_suffix('.').unwrap_or(raw_host);
    if host.is_empty() || host.starts_with('.') || host.contains("..") {
        return None;
    }
    let valid = host.bytes().all(|b| {
        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.') || (is_ipv6 && b == b':')
    });
    valid.then_some(host)
}

fn classify_watch_page<'a>(page: &ParsedUrl<'a>) -> Option<WatchSite<'a>> {
    if host_is_or_subdomain(page.host, "bilibili.com") {
        if BILIBILI_EXCLUDED_HOSTS
            .iter()
            .any(|h| host_is_or_subdomain(page.host, h))
            || BILIBILI_EXCLUDED_PATHS
                .iter()
                .any(|p| path_has_prefix(page.path, p))
        {
            return None;
        }
        if host_is_or_subdomain(page.host, "live.bilibili.com") {
            return is_bilibili_live_path(page.path).then_some(WatchSite::Bilibili);
        }
        return is_bilibili_watch_path(page.path).then_some(WatchSite::Bilibili);
    }

    if host_is_or_subdomain(page.host, "youtube.com") {
        if path_has_prefix(page.path, "/results") || path_has_prefix(page.path, "/feed") {
            return None;
        }
        if matches!(page.path, "/watch" | "/watch/") {
            let video_id = find_query_param(page.query, "v").filter(|id| is_valid_video_id(id));
            return Some(WatchSite::YouTube { video_id });
        }
        if let Some(id) = single_segment_after(page.path, "/live/")
            .or_else(|| single_segment_after(page.path, "/shorts/"))
        {
            let video_id = is_valid_video_id(id).then_some(id);
            return Some(WatchSite::YouTube { video_id });
        }
        return None;
    }

    if host_eq(page.host, "youtu.be") || host_eq(page.host, "www.youtu.be") {
        let id = single_segment_after(page.path, "/")?;
        return Some(WatchSite::YouTube {
            video_id: is_valid_video_id(id).then_some(id),
        });
    }

    if host_eq(page.host, "twitch.tv")
        || host_eq(page.host, "www.twitch.tv")
        || host_eq(page.host, "m.twitch.tv")
    {
        if let Some(id) = single_segment_after(page.path, "/videos/") {
            return (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
                .then_some(WatchSite::Twitch);
        }
        if let Some(channel) = single_segment_after(page.path, "/") {
            let valid_len = (2..=32).contains(&channel.len());
            let valid_chars = channel
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_');
            let excluded = TWITCH_EXCLUDED_SEGMENTS
                .iter()
                .any(|seg| channel.eq_ignore_ascii_case(seg));
            return (valid_len && valid_chars && !excluded).then_some(WatchSite::Twitch);
        }
    }

    if host_eq(page.host, "v.douyu.com") {
        let show_id = single_segment_after(page.path, "/show/")?;
        return is_slug(show_id).then_some(WatchSite::Douyu);
    }

    if host_eq(page.host, "douyu.com")
        || host_eq(page.host, "www.douyu.com")
        || host_eq(page.host, "m.douyu.com")
    {
        if let Some(room_id) = single_segment_after(page.path, "/") {
            if is_all_digits(room_id) {
                return Some(WatchSite::Douyu);
            }
        }
        if let Some(topic) = single_segment_after(page.path, "/topic/") {
            let has_rid = find_query_param(page.query, "rid").is_some_and(is_all_digits);
            return (is_slug(topic) && has_rid).then_some(WatchSite::Douyu);
        }
        return None;
    }

    if host_eq(page.host, "huya.com")
        || host_eq(page.host, "www.huya.com")
        || host_eq(page.host, "m.huya.com")
    {
        let room = single_segment_after(page.path, "/")?;
        let valid = (2..=32).contains(&room.len()) && is_slug(room);
        let excluded = HUYA_EXCLUDED_SEGMENTS
            .iter()
            .any(|seg| room.eq_ignore_ascii_case(seg));
        return (valid && !excluded).then_some(WatchSite::Huya);
    }

    if host_eq(page.host, "live.douyin.com") {
        let room_id = single_segment_after(page.path, "/")?;
        return is_all_digits(room_id).then_some(WatchSite::Douyin);
    }

    if host_eq(page.host, "douyin.com") || host_eq(page.host, "www.douyin.com") {
        if let Some(id) =
            single_segment_after(page.path, "/video/").or_else(|| single_segment_after(page.path, "/note/"))
        {
            if is_all_digits(id) {
                return Some(WatchSite::Douyin);
            }
        }
        return find_query_param(page.query, "modal_id")
            .is_some_and(is_all_digits)
            .then_some(WatchSite::Douyin);
    }

    if host_eq(page.host, "kick.com") || host_eq(page.host, "www.kick.com") {
        if let Some(id) = single_segment_after(page.path, "/video/") {
            return is_slug(id).then_some(WatchSite::Kick);
        }
        if let Some((chan, id)) = kick_channel_vod_segments(page.path) {
            let valid_chan = (2..=32).contains(&chan.len())
                && is_slug(chan)
                && !KICK_EXCLUDED_SEGMENTS
                    .iter()
                    .any(|seg| chan.eq_ignore_ascii_case(seg));
            return (valid_chan && is_slug(id)).then_some(WatchSite::Kick);
        }
        if let Some(chan) = single_segment_after(page.path, "/") {
            let valid = (2..=32).contains(&chan.len())
                && is_slug(chan)
                && !KICK_EXCLUDED_SEGMENTS
                    .iter()
                    .any(|seg| chan.eq_ignore_ascii_case(seg));
            return valid.then_some(WatchSite::Kick);
        }
        return None;
    }

    if is_jellyfin_watch_page(page) {
        return Some(WatchSite::Jellyfin);
    }

    if is_plex_watch_page(page) {
        return Some(WatchSite::Plex);
    }

    None
}

fn is_all_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit())
}

fn is_slug(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn kick_channel_vod_segments(path: &str) -> Option<(&str, &str)> {
    let rest = path.strip_prefix('/')?;
    let trimmed = rest.strip_suffix('/').unwrap_or(rest);
    let mut parts = trimmed.split('/');
    let chan = parts.next()?;
    let videos = parts.next()?;
    let id = parts.next()?;
    if parts.next().is_some() || !videos.eq_ignore_ascii_case("videos") {
        return None;
    }
    Some((chan, id))
}

fn has_jellyfin_host_label(host: &str) -> bool {
    let mut parts = host.split('.').peekable();
    while let Some(part) = parts.next() {
        if parts.peek().is_some() && part.eq_ignore_ascii_case("jellyfin") {
            return true;
        }
    }
    false
}

fn is_web_index_path(path: &str, prefixes: &[&str]) -> bool {
    for prefix in prefixes {
        if let Some(rest) = strip_prefix_ci(path, prefix) {
            if rest.is_empty() || rest.eq_ignore_ascii_case("index.html") {
                return true;
            }
        }
    }
    false
}

fn hash_route_after(fragment: &str) -> Option<&str> {
    let without_hash = fragment.strip_prefix('#')?;
    let without_bang = without_hash.strip_prefix('!').unwrap_or(without_hash);
    without_bang.strip_prefix('/')
}

fn hash_matches_routes(fragment: &str, routes: &[&str]) -> bool {
    let Some(route_tail) = hash_route_after(fragment) else {
        return false;
    };
    routes.iter().any(|route| {
        if let Some(rest) = strip_prefix_ci(route_tail, route) {
            rest.is_empty() || rest.starts_with('/') || rest.starts_with('?')
        } else {
            false
        }
    })
}

fn is_jellyfin_instance(page: &ParsedUrl<'_>) -> bool {
    if has_jellyfin_host_label(page.host) || matches!(page.port, Some("8096" | "8920")) {
        return true;
    }
    is_web_index_path(page.path, &["/web/", "/jellyfin/web/"])
        && hash_matches_routes(page.fragment, &["video", "details", "home", "movies", "tv"])
}

fn is_jellyfin_watch_page(page: &ParsedUrl<'_>) -> bool {
    is_jellyfin_instance(page)
        && (hash_matches_routes(page.fragment, &["video"])
            || starts_with_ci(page.path, "/web/video")
            || starts_with_ci(page.path, "/jellyfin/web/video"))
}

fn hash_has_plex_server(fragment: &str) -> bool {
    let Some(route_tail) = hash_route_after(fragment) else {
        return false;
    };
    let Some(rest) = strip_prefix_ci(route_tail, "server/") else {
        return false;
    };
    let server_id = first_segment(rest);
    is_slug(server_id)
}

fn hash_is_plex_server_play(fragment: &str) -> bool {
    let Some(route_tail) = hash_route_after(fragment) else {
        return false;
    };
    let Some(rest) = strip_prefix_ci(route_tail, "server/") else {
        return false;
    };
    let Some((server_id, after_server)) = rest.split_once('/') else {
        return false;
    };
    if server_id.is_empty() {
        return false;
    }
    match strip_prefix_ci(after_server, "play") {
        Some(tail) => tail.is_empty() || tail.starts_with('/') || tail.starts_with('?'),
        None => false,
    }
}

fn is_plex_instance(page: &ParsedUrl<'_>) -> bool {
    let host_match = host_eq(page.host, "app.plex.tv")
        || (page.host.len() > ".plex.direct".len()
            && page.host[page.host.len() - ".plex.direct".len()..]
                .eq_ignore_ascii_case(".plex.direct"));
    if host_match || matches!(page.port, Some("32400")) {
        return true;
    }
    is_web_index_path(page.path, &["/web/", "/desktop/"]) && hash_has_plex_server(page.fragment)
}

fn is_plex_watch_page(page: &ParsedUrl<'_>) -> bool {
    is_plex_instance(page)
        && (hash_matches_routes(page.fragment, &["video", "player"])
            || hash_is_plex_server_play(page.fragment))
}

fn is_bilibili_live_path(path: &str) -> bool {
    let digits = single_segment_after(path, "/blanc/")
        .or_else(|| single_segment_after(path, "/"));
    digits.is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

fn is_bilibili_watch_path(path: &str) -> bool {
    if let Some(rest) = strip_prefix_ci(path, "/video/") {
        let seg = first_segment(rest);
        if let Some(body) = strip_prefix_ci(seg, "bv") {
            return !body.is_empty() && body.bytes().all(|b| b.is_ascii_alphanumeric());
        }
        if let Some(body) = strip_prefix_ci(seg, "av") {
            return !body.is_empty() && body.bytes().all(|b| b.is_ascii_digit());
        }
        return false;
    }
    if let Some(rest) = strip_prefix_ci(path, "/bangumi/play/") {
        let seg = first_segment(rest);
        if let Some(body) = strip_prefix_ci(seg, "ep").or_else(|| strip_prefix_ci(seg, "ss")) {
            return !body.is_empty() && body.bytes().all(|b| b.is_ascii_digit());
        }
        return false;
    }
    if let Some(rest) = strip_prefix_ci(path, "/list/") {
        return !first_segment(rest).is_empty();
    }
    false
}

fn is_protected_resource(res: &ParsedUrl<'_>) -> bool {
    if PROTECTED_HOSTS
        .iter()
        .any(|h| host_is_or_subdomain(res.host, h))
    {
        return true;
    }
    if has_label_with_single_tld(res.host, "bilivideo")
        || has_host_label(res.host, "video-weaver")
        || has_host_label(res.host, "aisubtitle")
    {
        return true;
    }
    if path_has_prefix(res.path, "/api/timedtext") {
        return true;
    }
    host_eq(res.host, "api.bilibili.com") && starts_with_ci(res.path, "/x/v2/dm/")
}

fn is_tracker_resource(res: &ParsedUrl<'_>) -> bool {
    if TRACKER_HOSTS
        .iter()
        .any(|h| host_is_or_subdomain(res.host, h))
    {
        return true;
    }
    if host_is_or_subdomain(res.host, "youtube.com") {
        if path_has_prefix(res.path, "/api/stats/watchtime")
            || path_has_prefix(res.path, "/api/stats/playback")
        {
            return false;
        }
        return starts_with_ci(res.path, "/api/stats/")
            || starts_with_ci(res.path, "/pagead/")
            || path_has_prefix(res.path, "/ptracking");
    }
    false
}

fn is_blocked_watch_image(site: WatchSite<'_>, res: &ParsedUrl<'_>) -> bool {
    match site {
        // Bilibili shares `/bfs/face/` and `/bfs/archive/` between hidden recommendations
        // and in-player UP avatar danmaku / active posters; hidden-area images are released
        // cleanly by DOM selectors in `src/adapters/bilibili.ts` instead.
        WatchSite::Bilibili => false,
        WatchSite::YouTube { video_id } => {
            if host_eq(res.host, "yt3.ggpht.com")
                || host_eq(res.host, "yt3.googleusercontent.com")
            {
                return true;
            }
            if host_eq(res.host, "i.ytimg.com") || host_eq(res.host, "i9.ytimg.com") {
                let Some(current_id) = video_id else {
                    return false;
                };
                let Some(rest) = strip_prefix_ci(res.path, "/vi/") else {
                    return false;
                };
                let Some((img_id, _)) = rest.split_once('/') else {
                    return false;
                };
                return !img_id.is_empty() && img_id != current_id;
            }
            false
        }
        WatchSite::Twitch => {
            host_eq(res.host, "static-cdn.jtvnw.net")
                && (starts_with_ci(res.path, "/previews-ttv/")
                    || starts_with_ci(res.path, "/jtv_user_pictures/"))
        }
        // Keep new site adapters conservative: hidden recommendation images are released by
        // DOM selectors while global trackers remain blocked above.
        WatchSite::Douyu
        | WatchSite::Huya
        | WatchSite::Douyin
        | WatchSite::Kick
        | WatchSite::Jellyfin
        | WatchSite::Plex => false,
    }
}

fn host_eq(host: &str, target: &str) -> bool {
    host.eq_ignore_ascii_case(target)
}

fn host_is_or_subdomain(host: &str, domain: &str) -> bool {
    if host.eq_ignore_ascii_case(domain) {
        return true;
    }
    if host.len() <= domain.len() + 1 {
        return false;
    }
    let split = host.len() - domain.len();
    host.as_bytes()[split - 1] == b'.' && host[split..].eq_ignore_ascii_case(domain)
}

fn has_label_with_single_tld(host: &str, label: &str) -> bool {
    let mut parts = host.split('.').rev();
    let Some(tld) = parts.next() else {
        return false;
    };
    let Some(domain) = parts.next() else {
        return false;
    };
    !tld.is_empty()
        && tld.bytes().all(|b| b.is_ascii_alphabetic())
        && domain.eq_ignore_ascii_case(label)
}

fn has_host_label(host: &str, label: &str) -> bool {
    host.split('.')
        .any(|part| part.eq_ignore_ascii_case(label))
}

fn strip_prefix_ci<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let head = input.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then_some(&input[prefix.len()..])
}

fn starts_with_ci(input: &str, prefix: &str) -> bool {
    strip_prefix_ci(input, prefix).is_some()
}

fn path_has_prefix(path: &str, prefix: &str) -> bool {
    match strip_prefix_ci(path, prefix) {
        Some(rest) => rest.is_empty() || rest.starts_with('/'),
        None => false,
    }
}

fn first_segment(rest: &str) -> &str {
    rest.split('/').next().unwrap_or(rest)
}

fn single_segment_after<'a>(path: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = strip_prefix_ci(path, prefix)?;
    let trimmed = rest.strip_suffix('/').unwrap_or(rest);
    if trimmed.is_empty() || trimmed.contains('/') {
        return None;
    }
    Some(trimmed)
}

fn find_query_param<'a>(query: &'a str, target_key: &str) -> Option<&'a str> {
    for pair in query.split('&') {
        if let Some((key, val)) = pair.split_once('=') {
            if key == target_key && !val.is_empty() {
                return Some(val);
            }
        }
    }
    None
}

fn is_valid_video_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BILI_WATCH: &str = "https://www.bilibili.com/video/BV1xx411c7mD?p=1";
    const YT_WATCH: &str = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
    const TWITCH_WATCH: &str = "https://www.twitch.tv/shroud";
    const ALL_KINDS: [ResourceKind; 4] = [
        ResourceKind::Image,
        ResourceKind::FetchOrXhr,
        ResourceKind::Ping,
        ResourceKind::Other,
    ];
    const NON_IMAGE_KINDS: [ResourceKind; 3] = [
        ResourceKind::FetchOrXhr,
        ResourceKind::Ping,
        ResourceKind::Other,
    ];

    fn blocks(page: &str, url: &str, kind: ResourceKind) -> bool {
        should_block_resource(page, url, kind, true, true)
    }

    #[test]
    fn disabled_flags_always_allow() {
        let tracker = "https://data.bilibili.com/log/web";
        let image = "https://i0.hdslb.com/bfs/archive/abc.jpg";
        assert!(!should_block_resource(BILI_WATCH, tracker, ResourceKind::FetchOrXhr, false, true));
        assert!(!should_block_resource(BILI_WATCH, tracker, ResourceKind::FetchOrXhr, true, false));
        assert!(!should_block_resource(BILI_WATCH, image, ResourceKind::Image, false, false));
    }

    #[test]
    fn recognizes_only_supported_watch_pages() {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct WatchVectors {
            watch_pages: Vec<String>,
            short_link_watch_pages: Vec<String>,
            self_hosted_watch_pages: Vec<String>,
            non_watch_pages: Vec<String>,
            self_hosted_non_watch_pages: Vec<String>,
        }

        let vectors: WatchVectors = serde_json::from_str(include_str!(
            "../../../../src/adapters/watch-page-vectors.json"
        ))
        .expect("parse shared watch-page vectors");
        let tracker = "https://www.google-analytics.com/g/collect";

        for page in vectors
            .watch_pages
            .iter()
            .chain(vectors.short_link_watch_pages.iter())
            .chain(vectors.self_hosted_watch_pages.iter())
        {
            assert!(
                blocks(page, tracker, ResourceKind::Ping),
                "expected watch page: {page}"
            );
        }
        for page in vectors
            .non_watch_pages
            .iter()
            .chain(vectors.self_hosted_non_watch_pages.iter())
        {
            assert!(
                !blocks(page, tracker, ResourceKind::Ping),
                "expected non-watch page: {page}"
            );
        }
    }

    #[test]
    fn blocks_trackers_and_rejects_query_spoofs() {
        let blocked = [
            "https://data.bilibili.com/v2/log/web",
            "https://sub.data.bilibili.com:443/log",
            "https://CM.BILIBILI.COM/cm/api/receive/content/pc",
            "https://www.google-analytics.com/collect",
            "https://stats.g.doubleclick.net/r/collect",
            "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
            "https://www.youtube.com/api/stats/qoe?docid=abc",
            "https://www.youtube.com/pagead/viewthroughconversion/123/",
            "https://www.youtube.com/ptracking?pltype=content",
            "https://www.youtube.com/ptracking/sub",
            "https://spade.twitch.tv/track",
            "https://countess.twitch.tv/ping.gif",
        ];
        for url in blocked {
            for kind in ALL_KINDS {
                assert!(blocks(YT_WATCH, url, kind), "expected tracker to block: {url} ({kind:?})");
            }
        }

        let allowed = [
            "https://example.com/api?ref=https://data.bilibili.com/log",
            "https://notdata.bilibili.com/log",
            "https://evil-doubleclick.net/ad",
            "https://www.youtube.com/ptracking_info",
            "https://www.youtube.com/api/stats/watchtime?docid=dQw4w9WgXcQ",
            "https://www.youtube.com/api/stats/playback?docid=dQw4w9WgXcQ",
            "https://example.com/api/stats/qoe",
        ];
        for url in allowed {
            assert!(!blocks(YT_WATCH, url, ResourceKind::FetchOrXhr), "should allow: {url}");
        }
    }

    #[test]
    fn blocks_watch_images_only_for_image_kind() {
        let cases = [
            (YT_WATCH, "https://yt3.ggpht.com/ytc/avatar=s88"),
            (YT_WATCH, "https://yt3.googleusercontent.com/ytc/avatar=s88"),
            (YT_WATCH, "https://i.ytimg.com/vi/otherVid999/hqdefault.jpg"),
            (YT_WATCH, "https://i9.ytimg.com/vi/otherVid999/mqdefault.jpg"),
            (TWITCH_WATCH, "https://static-cdn.jtvnw.net/previews-ttv/live_user_other-440x248.jpg"),
            (TWITCH_WATCH, "https://static-cdn.jtvnw.net/jtv_user_pictures/avatar-70x70.png"),
        ];
        for (page, url) in cases {
            assert!(blocks(page, url, ResourceKind::Image), "expected image to block: {url}");
            for kind in NON_IMAGE_KINDS {
                assert!(!blocks(page, url, kind), "should allow non-image: {url} ({kind:?})");
            }
        }
    }

    #[test]
    fn preserves_youtube_current_thumbnail_storyboard_and_fail_open() {
        let same_thumb = "https://i.ytimg.com/vi/dQw4w9WgXcQ/maxresdefault.jpg";
        let other_thumb = "https://i.ytimg.com/vi/dQw4w9WgXcq/hqdefault.jpg";
        let storyboard = "https://i.ytimg.com/sb/otherVid999/storyboard3_L0/M0.jpg";

        assert!(!blocks(YT_WATCH, same_thumb, ResourceKind::Image));
        assert!(blocks(YT_WATCH, other_thumb, ResourceKind::Image));
        assert!(!blocks(YT_WATCH, storyboard, ResourceKind::Image));

        for page in [
            "https://www.youtube.com/live/dQw4w9WgXcQ",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ",
        ] {
            assert!(!blocks(page, same_thumb, ResourceKind::Image));
            assert!(blocks(page, other_thumb, ResourceKind::Image));
        }

        // Missing or empty `?v=` must fail-open for `/vi/`.
        assert!(!blocks("https://www.youtube.com/watch?list=PL123", other_thumb, ResourceKind::Image));
        assert!(!blocks("https://www.youtube.com/watch?v=", other_thumb, ResourceKind::Image));
    }

    #[test]
    fn protects_playback_danmaku_subtitles_auth_and_static_assets() {
        let protected = [
            "https://passport.bilibili.com/x/passport-login/web/qrcode/poll",
            "https://accounts.google.com/ServiceLogin",
            "https://id.twitch.tv/oauth2/token",
            "https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/b",
            "https://hcaptcha.com/checkcaptcha",
            "https://www.recaptcha.net/recaptcha/api.js",
            "https://api.geetest.com/get.php",
            "https://www.gstatic.com/recaptcha/releases/abc/styles.css",
            "https://rr1---sn-abc.googlevideo.com/videoplayback",
            "https://upos-sz-mirrorcos.bilivideo.com/upgcxcode/video.m4s",
            "https://cn-zj.bilivideo.cn/live-bvc/stream.m3u8",
            "https://usher.ttvnw.net/api/channel/hls/shroud.m3u8",
            "https://video-weaver.lax01.hls.ttvnw.net/v1/playlist/abc.m3u8",
            "https://www.youtube.com/api/timedtext?v=dQw4w9WgXcQ",
            "https://aisubtitle.hdslb.com/bfs/ai_subtitle/prod/123.json",
            "https://comment.bilibili.com/123456.xml",
            "https://api.bilibili.com/x/v2/dm/web/seg.so",
            "https://s1.hdslb.com/bfs/static/player/main/core.js",
            "https://i0.hdslb.com/bfs/static/jinkela/player/icon.png",
            "https://i0.hdslb.com/bfs/face/up-danmaku-avatar.jpg",
            "https://i1.hdslb.com/bfs/archive/current-poster.jpg",
            "https://static-cdn.jtvnw.net/emoticons/v2/25/default/dark/1.0",
        ];
        for url in protected {
            for kind in ALL_KINDS {
                assert!(!blocks(BILI_WATCH, url, kind), "should protect: {url}");
            }
        }
    }

    #[test]
    fn handles_malformed_urls_schemes_ports_case_and_userinfo_spoofing() {
        let allowed = [
            "https://data.bilibili.com@good.com/log",
            r"https://data.bilibili.com\@good.com/log",
            "data:image/png;base64,iVBORw0KGgo=",
            "blob:https://www.bilibili.com/12345",
            "about:blank",
            "ftp://data.bilibili.com/log",
            "https://data.bilibili.com:badport/log",
            "https://data.bilibili.com:80:90/log",
            "https://data.bilibili.com../log",
        ];
        for url in allowed {
            assert!(!blocks(BILI_WATCH, url, ResourceKind::FetchOrXhr), "should allow: {url}");
        }
        assert!(!blocks("not a url", "https://data.bilibili.com/log", ResourceKind::FetchOrXhr));
        assert!(blocks(
            "HTTPS://WWW.BILIBILI.COM:443/video/BV1xx411c7mD#reply",
            "HTTP://DATA.BILIBILI.COM:80/log",
            ResourceKind::FetchOrXhr,
        ));
        assert!(blocks(BILI_WATCH, "https://data.bilibili.com./log", ResourceKind::FetchOrXhr));
    }
}
