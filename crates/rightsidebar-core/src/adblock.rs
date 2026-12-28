//! Zero-allocation hot-path ad blocker engine.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

const BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "googleadservices.com",
    "adservice.google.com", "pagead2.googlesyndication.com", "tpc.googlesyndication.com",
    "ads.youtube.com", "adnxs.com", "adsymptotic.com", "taboola.com", "outbrain.com",
    "criteo.com", "criteo.net", "pubmatic.com", "rubiconproject.com", "openx.net",
    "adsrvr.org", "moatads.com", "amazon-adsystem.com", "popads.net", "popcash.net",
    "propellerads.com", "propellerclick.com", "mgid.com", "revcontent.com",
    "adsterra.com", "adsterratools.com", "exoclick.com", "scorecardresearch.com",
    "quantserve.com", "hotjar.com", "adroll.com", "casalemedia.com", "indexww.com",
    "yieldmo.com", "smartadserver.com", "bidswitch.net", "sharethrough.com", "zedo.com",
    "clickadu.com", "hilltopads.net", "trafficjunky.net", "juicyads.com", "adcolony.com",
    "applovin.com", "vungle.com", "inmobi.com", "flurry.com", "advertising.com",
    "adform.net", "adtechus.com", "mediavine.com", "adthrive.com", "3lift.com",
    "lijit.com", "contextweb.com", "undertone.com", "teads.tv", "spotxchange.com",
    "springserve.com", "aniview.com", "connatix.com", "bluekai.com", "krxd.net",
    "demdex.net", "omtrdc.net", "2mdn.net", "serving-sys.com", "flashtalking.com",
    "innovid.com", "doubleverify.com", "adsafeprotected.com",
];

const SAFE_HOSTS: &[&str] = &[
    "googlevideo.com",
    "accounts.google.com",
    "myaccount.google.com",
    "login.microsoftonline.com",
    "login.live.com",
];

fn blocked_set() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| BLOCKED_DOMAINS.iter().copied().collect())
}

fn safe_set() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| SAFE_HOSTS.iter().copied().collect())
}

/// Thread-safe ad blocker with atomic counters.
#[derive(Debug, Default)]
pub struct AdBlockEngine {
    total_blocked: AtomicU64,
    per_tab: Mutex<HashMap<String, u64>>,
}

impl AdBlockEngine {
    /// Creates a new ad blocker engine with zeroed counters.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns total blocked requests across all tabs.
    pub fn total_blocked(&self) -> u64 {
        self.total_blocked.load(Ordering::Relaxed)
    }

    /// Returns blocked count for one tab ID.
    pub fn tab_blocked(&self, tab_id: &str) -> u64 {
        self.per_tab
            .lock()
            .ok()
            .and_then(|m| m.get(tab_id).copied())
            .unwrap_or(0)
    }

    /// Resets blocked count for a tab on navigation start.
    pub fn reset_tab(&self, tab_id: &str) {
        if let Ok(mut m) = self.per_tab.lock() {
            m.insert(tab_id.to_string(), 0);
        }
    }

    /// Increments global and per-tab blocked counters.
    pub fn record_blocked(&self, tab_id: &str) {
        self.total_blocked.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut m) = self.per_tab.lock() {
            *m.entry(tab_id.to_string()).or_insert(0) += 1;
        }
    }

    /// Returns `true` if `request_url` should be blocked for `page_url`.
    ///
    /// ```
    /// use rightsidebar_core::adblock::AdBlockEngine;
    /// let engine = AdBlockEngine::new();
    /// assert!(engine.should_block("https://pagead2.googlesyndication.com/pagead/js", "https://example.com", true, &[]));
    /// assert!(!engine.should_block("https://rr1.googlevideo.com/videoplayback", "https://www.youtube.com", true, &[]));
    /// ```
    pub fn should_block(
        &self,
        request_url: &str,
        page_url: &str,
        enabled: bool,
        whitelist: &[String],
    ) -> bool {
        if !enabled || request_url.is_empty() {
            return false;
        }
        let Some((req_host, req_path)) = extract_host_and_path(request_url) else {
            return false;
        };
        if req_host.is_empty() || req_host == "localhost" {
            return false;
        }
        if matches_domain_set(req_host, safe_set()) {
            return false;
        }
        if !whitelist.is_empty() && is_whitelisted(page_url, whitelist) {
            return false;
        }
        if matches_domain_set(req_host, blocked_set()) {
            return true;
        }
        if (eq_ignore_ascii(req_host, "youtube.com") || ends_with_domain(req_host, "youtube.com"))
            && (req_path.starts_with("/pagead/")
                || req_path.starts_with("/api/stats/ads")
                || req_path.starts_with("/get_midroll_info")
                || req_path.starts_with("/ptracking"))
        {
            return true;
        }
        false
    }

    /// Builds the document-start cosmetic ad-hiding script injected into WebView2.
    pub fn build_document_start_script(enabled: bool, whitelist: &[String]) -> String {
        let wl_json = serde_json::to_string(whitelist).unwrap_or_else(|_| "[]".to_string());
        format!(
            r#"(()=>{{try{{if(!{enabled})return;const wl={wl_json};const h=(location.hostname||'').toLowerCase().replace(/^www\./,'');if(!h||wl.some(w=>{{const lw=(w||'').toLowerCase();return h===lw||h.endsWith('.'+lw);}}))return;if(window.__rsAdBlock)return;window.__rsAdBlock=true;const s=document.createElement('style');s.textContent='.adsbygoogle,[id^="google_ads_"],ytd-ad-slot-renderer,ytd-promoted-sparkles-web-renderer,.video-ads,.ytp-ad-module{{display:none!important;}}';(document.head||document.documentElement).appendChild(s);if(h==='youtube.com'||h.endsWith('.youtube.com')){{setInterval(()=>{{const v=document.querySelector('video');const ad=document.querySelector('.ad-showing');if(ad&&v&&isFinite(v.duration)&&v.duration>0){{v.currentTime=v.duration;const skip=document.querySelector('.ytp-ad-skip-button,.ytp-skip-ad-button');if(skip)skip.click();}}}},400);}}}}catch(_){{}}}})();"#,
        )
    }
}

/// Checks whether a page URL matches any whitelisted host.
pub fn is_whitelisted(page_url: &str, whitelist: &[String]) -> bool {
    let Some((host, _)) = extract_host_and_path(page_url) else {
        return false;
    };
    let clean = strip_www(host);
    whitelist.iter().any(|w| {
        let lw = strip_www(w.trim());
        !lw.is_empty() && (eq_ignore_ascii(clean, lw) || ends_with_domain(clean, lw))
    })
}

/// Extracts `(host, path)` from an HTTP/HTTPS URL without allocating.
pub fn extract_host_and_path(url: &str) -> Option<(&str, &str)> {
    let bytes = url.as_bytes();
    let rest = if bytes.len() >= 8 && bytes[..8].eq_ignore_ascii_case(b"https://") {
        &url[8..]
    } else if bytes.len() >= 7 && bytes[..7].eq_ignore_ascii_case(b"http://") {
        &url[7..]
    } else {
        return None;
    };
    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let host_port = authority.split('@').next_back().unwrap_or(authority);
    let host = host_port.split(':').next().unwrap_or(host_port);
    Some((host, path))
}

fn strip_www(host: &str) -> &str {
    let bytes = host.as_bytes();
    if bytes.len() > 4 && bytes[..4].eq_ignore_ascii_case(b"www.") {
        &host[4..]
    } else {
        host
    }
}

fn eq_ignore_ascii(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn ends_with_domain(host: &str, suffix: &str) -> bool {
    let h_bytes = host.as_bytes();
    let s_bytes = suffix.as_bytes();
    if h_bytes.len() <= s_bytes.len() {
        return false;
    }
    let start = h_bytes.len() - s_bytes.len();
    h_bytes[start - 1] == b'.' && h_bytes[start..].eq_ignore_ascii_case(s_bytes)
}

fn matches_domain_set(host: &str, set: &HashSet<&'static str>) -> bool {
    let mut cur = host;
    // Fast zero-alloc path when host is already ASCII lowercase.
    if host.bytes().all(|b| !b.is_ascii_uppercase()) {
        loop {
            if set.contains(cur) {
                return true;
            }
            match cur.find('.') {
                Some(dot) if dot + 1 < cur.len() => cur = &cur[dot + 1..],
                _ => return false,
            }
        }
    }
    let owned = host.to_ascii_lowercase();
    let mut slice = owned.as_str();
    loop {
        if set.contains(slice) {
            return true;
        }
        match slice.find('.') {
            Some(dot) if dot + 1 < slice.len() => slice = &slice[dot + 1..],
            _ => return false,
        }
    }
}
