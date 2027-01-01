//! Allow-list suggestions for a device that should only reach what it already
//! uses: a camera, a TV, a plug. Turns the names it asked for into the entries
//! a default-deny profile needs to keep it working.

use std::collections::BTreeMap;

use crate::names::{has_suffix, normalise};

/// This many names under one registrable domain become a single entry for the
/// domain. Devices rotate through numbered hosts (`api3.vendor.com`), and an
/// entry per host would break them as soon as the next number came up.
const COLLAPSE_AT: usize = 3;

/// Clouds anyone can rent a name under. An entry for the whole domain would
/// let the device reach every other tenant too, so these stay exact. Hosting
/// domains on the public suffix list (`cloudfront.net`) need no mention: each
/// name under them is already its own registrable domain.
const SHARED_HOSTING: &[&str] = &[
    "akadns.net",
    "akamai.net",
    "akamaiedge.net",
    "akamaized.net",
    "aliyuncs.com",
    "amazonaws.com",
    "azure.com",
    "azure-devices.net",
    "azureedge.net",
    "cloudapp.net",
    "cloudflare.net",
    "edgekey.net",
    "edgesuite.net",
    "fastly.net",
    "googleapis.com",
    "googleusercontent.com",
    "myqcloud.com",
    "trafficmanager.net",
    "windows.net",
];

/// Encrypted-DNS servers and VPN entry points. A device allowed to reach one
/// could look up anything it likes, so they are never suggested.
const BYPASS: &[&str] = &[
    "chrome.cloudflare-dns.com",
    "cloudflare-dns.com",
    "dns.adguard-dns.com",
    "dns.adguard.com",
    "dns.alidns.com",
    "dns.google",
    "dns.google.com",
    "dns.nextdns.io",
    "dns.quad9.net",
    "doh.dns.sb",
    "doh.opendns.com",
    "doh.pub",
    "mask-h2.icloud.com",
    "mask.icloud.com",
    "one.one.one.one",
    "security.cloudflare-dns.com",
];

/// One entry to allow, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllowSuggestion {
    /// The entry: a name, covering everything beneath it.
    pub entry: String,
    /// Queries behind it.
    pub queries: u64,
    /// The names the device asked for that it covers.
    pub names: Vec<String>,
}

/// Why a name the device asked for is not suggested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    /// Every query was blocked, so the device already works without it.
    Blocked,
    /// It would let the device look names up around the filter.
    Bypass,
}

/// What [`suggest_allow`] made of a device's history.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct AllowSuggestions {
    /// Most used first.
    pub allow: Vec<AllowSuggestion>,
    pub skipped: Vec<(String, SkipReason)>,
}

/// Suggest entries covering `seen` — (name, queries, blocked queries) — the
/// names a device asked for. The caller leaves out local names: a default-deny
/// profile lets those through by itself.
pub fn suggest_allow(seen: impl IntoIterator<Item = (String, u64, u64)>) -> AllowSuggestions {
    let mut out = AllowSuggestions::default();
    let mut groups: BTreeMap<String, Vec<(String, u64)>> = BTreeMap::new();
    for (name, total, blocked) in seen {
        let name = normalise(&name);
        if name.is_empty() {
            continue;
        }
        if BYPASS.iter().any(|b| has_suffix(&name, b)) {
            out.skipped.push((name, SkipReason::Bypass));
        } else if blocked >= total {
            out.skipped.push((name, SkipReason::Blocked));
        } else {
            let group = registrable(&name).unwrap_or(&name).to_string();
            groups.entry(group).or_default().push((name, total));
        }
    }

    for (domain, mut names) in groups {
        names.sort();
        let shared = SHARED_HOSTING.iter().any(|s| has_suffix(&domain, s));
        // The bare domain among the names already covers all the others.
        let whole = !shared && (names.len() >= COLLAPSE_AT || names.iter().any(|n| n.0 == domain));
        if whole {
            out.allow.push(AllowSuggestion {
                entry: domain,
                queries: names.iter().map(|n| n.1).sum(),
                names: names.into_iter().map(|n| n.0).collect(),
            });
        } else {
            out.allow
                .extend(names.into_iter().map(|(name, queries)| AllowSuggestion {
                    entry: name.clone(),
                    queries,
                    names: vec![name],
                }));
        }
    }
    out.allow
        .sort_by(|a, b| b.queries.cmp(&a.queries).then(a.entry.cmp(&b.entry)));
    out
}

/// The registrable domain of `name`: one label past its public suffix.
fn registrable(name: &str) -> Option<&str> {
    let domain = psl::domain(name.as_bytes())?;
    std::str::from_utf8(domain.as_bytes()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(seen: &[(&str, u64, u64)]) -> AllowSuggestions {
        suggest_allow(seen.iter().map(|&(n, t, b)| (n.to_string(), t, b)))
    }

    fn entries(s: &AllowSuggestions) -> Vec<&str> {
        s.allow.iter().map(|a| a.entry.as_str()).collect()
    }

    #[test]
    fn a_few_names_stay_exact_and_many_become_their_domain() {
        let s = run(&[
            ("api.cam.test", 5, 0),
            ("time.cam.test", 4, 0),
            ("a1.vendor.co.uk", 10, 0),
            ("a2.vendor.co.uk", 10, 0),
            ("a3.vendor.co.uk", 10, 0),
        ]);
        assert_eq!(
            entries(&s),
            ["vendor.co.uk", "api.cam.test", "time.cam.test"]
        );
        assert_eq!(s.allow[0].queries, 30);
        assert_eq!(s.allow[0].names.len(), 3);
    }

    #[test]
    fn rented_hosting_is_never_opened_as_a_whole() {
        let s = run(&[
            ("a.iot.eu-west-1.amazonaws.com", 3, 0),
            ("b.iot.eu-west-1.amazonaws.com", 2, 0),
            ("c.iot.eu-west-1.amazonaws.com", 1, 0),
            ("d1.cloudfront.net", 3, 0),
            ("d2.cloudfront.net", 2, 0),
            ("d3.cloudfront.net", 1, 0),
        ]);
        assert_eq!(s.allow.len(), 6);
        assert!(!entries(&s).contains(&"amazonaws.com"));
        assert!(!entries(&s).contains(&"cloudfront.net"));
    }

    #[test]
    fn blocked_names_and_ways_around_the_filter_are_left_out() {
        let s = run(&[
            ("ads.tv.test", 9, 9),
            ("dns.google", 50, 0),
            ("abc.dns.nextdns.io", 5, 0),
            ("update.tv.test", 9, 2),
        ]);
        assert_eq!(entries(&s), ["update.tv.test"]);
        assert_eq!(
            s.skipped,
            [
                ("ads.tv.test".to_string(), SkipReason::Blocked),
                ("dns.google".to_string(), SkipReason::Bypass),
                ("abc.dns.nextdns.io".to_string(), SkipReason::Bypass),
            ]
        );
    }

    #[test]
    fn the_bare_domain_covers_its_other_names() {
        let s = run(&[("plug.test", 2, 0), ("mqtt.plug.test", 7, 0)]);
        assert_eq!(entries(&s), ["plug.test"]);
        assert_eq!(s.allow[0].queries, 9);
    }
}
