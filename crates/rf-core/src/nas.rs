//! The address of a NAS as the user types it in "Connect to NAS…", made into the UNC path Windows' SMB client opens.

/// `\\nas\share`, `nas\share`, `//nas/share`, `nas/share` or `smb://nas/share` (a folder inside the share may follow) → `\\nas\share`
/// with that folder after it. None without both a server and a share: the share is the place that is listed and kept in the sidebar
/// (`\\nas` alone is the list of the server's shares, which the folder view already shows).
pub fn unc_of(text: &str) -> Option<String> {
    let t = text.trim().trim_matches('"');
    let lower = t.to_ascii_lowercase();
    let rest = if lower.starts_with("smb://") || lower.starts_with("cifs://") { &t[t.find("://")? + 3..] } else { t };
    let rest = rest.trim_start_matches(['\\', '/']);
    // (user@ in an smb:// address: the name is asked for by Windows' own sign-in window, not taken from here)
    let rest = rest.split_once('@').filter(|(user, _)| !user.contains(['\\', '/'])).map_or(rest, |(_, r)| r);
    let parts: Vec<&str> = rest.split(['\\', '/']).filter(|p| !p.is_empty()).collect();
    let (server, _share) = (*parts.first()?, *parts.get(1)?);
    // (`C:\Users` is a local folder; `\\?\` and `\\.\` are Windows' own namespaces, no servers)
    let drive = server.len() == 2 && server.ends_with(':');
    if server == "?" || server == "." || drive {
        return None;
    }
    // (a port, smb://nas:445/share: SMB on Windows always uses 445, so it is dropped rather than refused)
    let server = match server.rsplit_once(':') {
        Some((host, port)) if !host.is_empty() && !host.contains(':') && port.chars().all(|c| c.is_ascii_digit()) => host,
        _ => server,
    };
    Some(format!(r"\\{server}\{}", parts[1..].join("\\")))
}

/// The share (`\\nas\share`) a UNC path from [`unc_of`] is in.
pub fn share_of(unc: &str) -> Option<String> {
    let rest = unc.strip_prefix(r"\\")?;
    let mut parts = rest.split('\\').filter(|p| !p.is_empty());
    let (server, share) = (parts.next()?, parts.next()?);
    Some(format!(r"\\{server}\{share}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_usual_way_of_writing_a_share_gives_its_unc_path() {
        for text in [r"\\nas\media", r"nas\media", "//nas/media", "nas/media", "smb://nas/media", "SMB://nas/media/", "  \"\\\\nas\\media\\\"  ", "smb://admin@nas/media", "smb://nas:445/media"] {
            assert_eq!(unc_of(text).as_deref(), Some(r"\\nas\media"), "{text}");
        }
        assert_eq!(unc_of("smb://192.168.1.20/fotos/2026").as_deref(), Some(r"\\192.168.1.20\fotos\2026"));
        assert_eq!(unc_of(r"\\nas.local\home\docs\").as_deref(), Some(r"\\nas.local\home\docs"));
    }

    #[test]
    fn a_server_alone_or_a_local_path_is_no_share() {
        assert_eq!(unc_of(r"\\nas"), None);
        assert_eq!(unc_of("smb://nas"), None);
        assert_eq!(unc_of(""), None);
        assert_eq!(unc_of(r"C:\Users"), None);
        assert_eq!(unc_of(r"\\?\C:\x"), None);
        assert_eq!(unc_of(r"\\.\pipe\x"), None);
    }

    #[test]
    fn the_share_of_a_folder_inside_it() {
        assert_eq!(share_of(r"\\nas\media\films\2026").as_deref(), Some(r"\\nas\media"));
        assert_eq!(share_of(r"\\nas\media").as_deref(), Some(r"\\nas\media"));
        assert_eq!(share_of(r"\\nas"), None);
    }
}
