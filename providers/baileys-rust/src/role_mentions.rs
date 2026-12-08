//! Native WhatsApp mentions for authenticated group role listings.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

fn mention_token(jid: &str) -> Option<&str> {
    let (user, domain) = jid.split_once('@')?;
    if matches!(domain, "lid" | "s.whatsapp.net")
        && !user.is_empty()
        && user.len() <= 32
        && user.bytes().all(|b| b.is_ascii_digit())
    {
        Some(user)
    } else {
        None
    }
}

/// The signed internal command contains only the current verified roster page.
/// Keep the actual JID in metadata, never infer a phone number from a LID.
pub fn render(body: String, signed_command: &str) -> (String, Vec<String>) {
    let mut words = signed_command.split_whitespace();
    if !matches!(words.next(), Some("=/>roles" | "=/>ranking"))
        || words.next() != Some("--members")
        || !words.next().is_some_and(|v| v.parse::<usize>().is_ok_and(|n| n > 0))
        || !words.next().is_some_and(|v| v.parse::<usize>().is_ok_and(|n| n > 0))
    {
        return (body, Vec::new());
    }
    let roster: Vec<&str> = words.collect();
    if roster.len() > 20 || roster.iter().any(|jid| mention_token(jid).is_none()) {
        return (body, Vec::new());
    }

    let mut rendered = String::with_capacity(body.len());
    let mut mentions = Vec::new();
    for segment in body.split_inclusive('\n') {
        let (line, newline) = match segment.strip_suffix('\n') {
            Some(line) => (line, "\n"),
            None => (segment, ""),
        };
        if let Some((jid, rank)) = line.split_once(": ") {
            if let Some(user) = mention_token(jid) {
                if roster.contains(&jid) {
                    rendered.push('@');
                    rendered.push_str(user);
                    if !mentions.iter().any(|entry: &String| entry == jid) {
                        mentions.push(jid.to_owned());
                    }
                } else {
                    // Fail closed if the controller returns an unexpected identity.
                    rendered.push_str("[Usuario no verificado]");
                }
                rendered.push_str(": ");
                rendered.push_str(rank);
                rendered.push_str(newline);
                continue;
            }
        }
        rendered.push_str(segment);
    }
    (rendered, mentions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mentions_only_assigned_rows_with_original_jids() {
        let body = "Control\n123@lid: owner-global\n456@s.whatsapp.net: co-owner\nPredeterminado: user\n";
        let (text, mentions) = render(body.into(), "=/>roles --members 1 1 123@lid 456@s.whatsapp.net 789@lid");
        assert_eq!(text, "Control\n@123: owner-global\n@456: co-owner\nPredeterminado: user\n");
        assert_eq!(mentions, vec!["123@lid", "456@s.whatsapp.net"]);
    }

    #[test]
    fn ranking_mentions_are_bound_to_the_verified_roster() {
        let (text, mentions) = render("123@lid: 100 XP\n999@lid: 200 XP".into(), "=/>ranking --members 1 1 123@lid");
        assert_eq!(text, "@123: 100 XP\n[Usuario no verificado]: 200 XP");
        assert_eq!(mentions, vec!["123@lid"]);
    }

    #[test]
    fn partial_response_and_duplicate_mentions() {
        let (text, mentions) = render("123@lid: Owner global\n123@lid: Owner global".into(), "=/>roles --members 2 3 123@lid");
        assert_eq!(text, "@123: Owner global\n@123: Owner global");
        assert_eq!(mentions, vec!["123@lid"]);
    }

    #[test]
    fn no_external_identity_and_no_global_catalog_mentions() {
        let body = "999@lid: co-owner";
        let (text, mentions) = render(body.into(), "=/>roles --members 1 1 123@lid");
        assert_eq!(text, "[Usuario no verificado]: co-owner");
        assert!(mentions.is_empty());
        assert_eq!(render(body.into(), "=/>roles --global"), (body.into(), Vec::new()));
    }

    #[test]
    fn empty_page_preserves_text() {
        let body = "No hay rangos distintos de user en esta página.";
        assert_eq!(render(body.into(), "=/>roles --members 1 1 123@lid"), (body.into(), Vec::new()));
    }
}
