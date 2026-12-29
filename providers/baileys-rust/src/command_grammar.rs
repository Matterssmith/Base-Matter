//! Canonical vocabulary for the active Matter command ingress.
//! Credits: Hecho por Lournyx Matterssmith [Lou-Nyx].
//!
//! Only declared, complete aliases are rewritten. Free-form input and
//! unknown commands are retained exactly; authorization is downstream.
pub fn normalize(text: &str) -> &str {
    match text.trim() {
        "=/>status chat" | "=/>chat status" | "=/>status full" | "=/>full status" => "=/>status",
        "=/>bot status" => "=/>status bot",
        "=/>socket status" => "=/>status socket",
        "=/>server status" | "=/>runtime status" | "=/>status runtime" => "=/>status server",
        "=/>global status" => "=/>status global",
        "=/>vault status" => "=/>vault status",
        "=/>device status" => "=/>status device",
        "=/>capture status" => "=/>status capture",
        "=/>classic menu" => "=/>menu classic",
        "=/>web menu" => "=/>menu web",
        "=/>buttons menu" => "=/>menu buttons",
        "=/>quick ping" => "=/>ping quick",
        "=/>detail ping" => "=/>ping detail",
        "=/>html test" => "=/>test html",
        "=/>native test" => "=/>test html native",
        "=/>rich test" => "=/>test html rich",
        "=/>bot help" => "=/>help bot",
        "=/>status help" => "=/>help status",
        "=/>menu help" => "=/>help menu",
        "=/>ping help" => "=/>help ping",
        "=/>test help" => "=/>help test",
        "=/>capture help" => "=/>help capture",
        "=/>role help" => "=/>help role",
        "=/>update help" => "=/>help update",
        "=/>bot tasks" => "=/>tasks bot",
        "=/>server tasks" => "=/>tasks server",
        "=/>menu set classic" => "=/>set menu classic",
        "=/>menu set web" => "=/>set menu web",
        "=/>menu set buttons" => "=/>set menu buttons",
        "=/>ping set 1" => "=/>set ping 1",
        "=/>ping set 2" => "=/>set ping 2",
        "=/>ping set 3" => "=/>set ping 3",
        "=/>ping set 4" => "=/>set ping 4",
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn declared_aliases_are_idempotent() {
        for (alias, canonical) in [
            ("=/>chat status", "=/>status"),
            ("=/>status full", "=/>status"),
            ("=/>bot status", "=/>status bot"),
            ("=/>socket status", "=/>status socket"),
            ("=/>server status", "=/>status server"),
            ("=/>capture status", "=/>status capture"),
            ("=/>device status", "=/>status device"),
            ("=/>web menu", "=/>menu web"),
            ("=/>menu set buttons", "=/>set menu buttons"),
            ("=/>bot tasks", "=/>tasks bot"),
        ] {
            assert_eq!(normalize(alias), canonical);
            assert_eq!(normalize(canonical), canonical);
        }
    }

    #[test]
    fn unknown_and_free_form_commands_are_unchanged() {
        for text in [
            "=/>eval let x = \"status bot\";  x",
            "=/>exec cargo test",
            "=/>bot status on",
            "=/>status unknown",
            "=/>server status extra",
            "=/>vault status",
            "bot status",
        ] {
            assert_eq!(normalize(text), text);
        }
    }
}
