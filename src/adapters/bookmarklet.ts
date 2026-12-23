export interface DeepLinkOptions {
  startSeconds?: number;
  autoGhost?: boolean;
}

export interface BookmarkletOptions {
  autoGhost?: boolean;
}

export function buildDeepLinkUrl(
  targetUrl: string,
  options?: DeepLinkOptions,
): string {
  const trimmed = targetUrl.trim();
  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    throw new Error("Invalid URL. Please provide an HTTP or HTTPS URL.");
  }

  if (parsed.protocol !== "http:" && parsed.protocol !== "https:") {
    throw new Error("Only HTTP and HTTPS URLs are supported.");
  }

  let deepLink = `ghosttv://play?url=${encodeURIComponent(parsed.toString())}`;

  if (
    typeof options?.startSeconds === "number" &&
    Number.isFinite(options.startSeconds)
  ) {
    const startSeconds = Math.floor(options.startSeconds);
    if (startSeconds > 0) {
      deepLink += `&t=${startSeconds}`;
    }
  }

  if (options?.autoGhost) {
    deepLink += "&ghost=1";
  }

  return deepLink;
}

export function buildOneClickBookmarklet(
  options?: BookmarkletOptions,
): string {
  const ghostParam = options?.autoGhost ? '+"&ghost=1"' : "";
  const body = [
    'if(location.protocol!=="http:"&&location.protocol!=="https:")return;',
    'var vs=Array.from(document.querySelectorAll("video"));',
    "var v=vs.find(function(x){var r=x.getBoundingClientRect();return !x.paused&&!x.ended&&r.width>0&&r.height>0;})",
    "||vs.find(function(x){return !x.paused&&!x.ended;})",
    "||vs.reduce(function(b,x){var r=x.getBoundingClientRect(),a=r.width*r.height;return a>b.a?{v:x,a:a}:b;},{v:null,a:0}).v",
    "||vs[0]||null;",
    "var t=0;",
    "if(v){t=isFinite(v.currentTime)?Math.floor(v.currentTime):0;try{v.pause();}catch(e){}}",
    `location.href="ghosttv://play?url="+encodeURIComponent(location.href)+(t>0?"&t="+t:"")${ghostParam};`,
  ].join("");

  return `javascript:(function(){${body}})();`;
}
