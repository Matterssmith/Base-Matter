//! Contextual help for verified outgoing response IDs; no message contents or secrets persisted.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use crate::console::Trace;
use baileys_rs::types::WaMessage;
use std::{collections::VecDeque, future::Future, sync::{Mutex, OnceLock}, time::{Duration, Instant}};

const LIMIT: usize = 512;
const TTL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HelpContext {
    pub family: &'static str,
    command: String,
    detail: &'static str,
}

impl HelpContext {
    pub fn render(&self, general: &str) -> String {
        if self.detail.is_empty() {
            return format!("📖 Ayuda sobre la respuesta\nComando: {}\nNo hay una explicación específica registrada para estos argumentos; consulta la ficha general.\n\n{}", self.command, general);
        }
        format!("📖 Ayuda específica: {}\nComando: {}\n\n{}\n\nLa ayuda describe la operación; no la vuelve a ejecutar.\nAyuda general: =/>help {}", self.family, self.command, self.detail, self.family.trim_start_matches("=/>"))
    }
}

// Only fixed documented argument combinations may enter the cache.
// Never retain raw free-form arguments, IDs, domains, tokens or Codex input.
fn describe(text: &str) -> Option<HelpContext> {
    let words: Vec<_> = text.split_whitespace().collect();
    let (family, detail) = match words.as_slice() {
        ["=/>test", "row"] => ("=/>test", "Envía una tarjeta NativeFlow con Audio, MP4 y Enlace. Pulsa cada botón; el bot debe confirmar la respuesta interactiva. Pruebas manuales: =/>test ack row audio, =/>test ack row mp4 y =/>test ack row link (una por mensaje). El ACK manual no demuestra una pulsación."),
        ["=/>test", "legacy"] => ("=/>test", "Muestra exclusivamente las pruebas clásicas y sus ACK Legacy."),
        ["=/>test", "row", "legacy"] => ("=/>test", "Envía ButtonsMessage clásico. El cliente puede ocultarlo; las pruebas manuales son =/>test ack legacy audio, =/>test ack legacy mp4 y =/>test ack legacy link."),
        ["=/>test", "ui"] => ("=/>test", "Envía dos botones y un selector NativeFlow. Prueba las opciones A, B, 1 y 2. Manualmente: =/>test ack ui a, =/>test ack ui b, =/>test ack ui one, =/>test ack ui two."),
        ["=/>test", "html"] => ("=/>test", "Prueba Rich HTML experimental. El retorno del SDK no prueba ACK del servidor ni visualización. Un rechazo se comunica como ACK de error."),
        ["=/>test", "html", "native"] => ("=/>test", "Prueba la variante HTML nativa. Requiere soporte de WhatsApp; aceptación del SDK no garantiza que el contenido se muestre."),
        ["=/>test", "html", "rich"] => ("=/>test", "Control AI Rich sin HTML; distingue la tarjeta Rich del renderizador HTML. El ACK no prueba visualización."),
        ["=/>test", "ack", "row"] => ("=/>test", "Sólo ACK Row: =/>test ack row audio, =/>test ack row mp4, =/>test ack row link."),
        ["=/>test", "ack", "ui"] => ("=/>test", "Sólo ACK UI: =/>test ack ui a, =/>test ack ui b, =/>test ack ui one, =/>test ack ui two."),
        ["=/>test", "ack", "legacy"] => ("=/>test", "Sólo ACK Legacy: =/>test ack legacy audio, =/>test ack legacy mp4, =/>test ack legacy link."),
        ["=/>test", "ack", "row" | "legacy", "audio" | "mp4" | "link"]
        | ["=/>test", "ack", "ui", "a" | "b" | "one" | "two"] => ("=/>test", "Comprueba la autorización del controlador para la selección indicada. El texto manual no demuestra pulsación; sólo un callback de protocolo reconocido permite confirmar el evento interactivo."),
        ["=/>ping", "1"] => ("=/>ping", "Nivel 1: muestra el total medido."),
        ["=/>ping", "2"] => ("=/>ping", "Nivel 2: muestra el total y métricas generales de IPC y procesamiento."),
        ["=/>ping", "3"] => ("=/>ping", "Nivel 3: muestra un desglose avanzado de la latencia."),
        ["=/>ping", "4" | "detail" | "detalle" | "detallado"] => ("=/>ping", "Nivel 4: desglose detallado de Socket, Process, Anti si existe, Local, Prep, Send y total. Socket es IPC local; Send mide el retorno del SDK, no la entrega al teléfono. La edición queda excluida."),
        ["=/>ping", "quick"] => ("=/>ping", "Modo rápido: mide IPC y procesamiento local antes del envío; no incluye transporte."),
        ["=/>all", "ping"] | ["=/>all", "ping", "1" | "2" | "3" | "4" | "quick" | "detail" | "detalle" | "detallado"] => ("=/>ping", "Solicita Ping a cada socket Matter activo que reciba el mensaje original del grupo y tenga permiso. No reenvía comandos ni alcanza otros chats."),
        ["=/>ping"] => ("=/>ping", "Usa el nivel predeterminado del socket; puede consultarse con =/>set ping."),
        ["=/>set", "ping", "1" | "2" | "3" | "4"] => ("=/>set ping", "Cambia el nivel predeterminado de Ping del socket. Los niveles explícitos de =/>ping siguen teniendo prioridad. Requiere autoridad del socket u owner global."),
        ["=/>set", "ping"] => ("=/>set ping", "Consulta el nivel predeterminado de Ping del socket."),
        ["=/>full", "menus"] => ("=/>menu", "Muestra los formatos Classic, Web y Buttons habilitados en el socket, sin cambiar el menú predeterminado ni las reglas de dispositivo."),
        ["=/>menu" | "=/>menú", "web"] => ("=/>menu", "Solicita el menú web mediante Rich HTML; el retorno del SDK no prueba visualización."),
        ["=/>menu" | "=/>menú", "classic"] => ("=/>menu", "Solicita el menú clásico de texto de Matter."),
        ["=/>menu" | "=/>menú", "buttons"] => ("=/>menu", "Solicita el menú con botones nativos; el cliente debe admitir NativeFlow."),
        ["=/>menu" | "=/>menú"] => ("=/>menu", "Abre el menú principal con el formato configurado."),
        ["=/>set", "menu", "web" | "classic" | "buttons"] => ("=/>set menu", "Selecciona el formato predeterminado del menú del socket. No cambia la compatibilidad del cliente WhatsApp."),
        ["=/>set", "menu"] => ("=/>set menu", "Consulta el formato de menú predeterminado del socket."),
        ["=/>set", "update", "restart"] => ("=/>set update", "Activa el reinicio automático tras verificar una revisión nueva. Un fallo de compilación conserva la versión anterior."),
        ["=/>set", "update", "reload"] => ("=/>set update", "Configura la reconexión del socket con el mismo binario; no activa código Rust nuevo."),
        ["=/>set", "update", "manual" | "none"] => ("=/>set update", "Prepara las actualizaciones verificadas sin reinicio automático. Usa =/>restart para activarlas."),
        ["=/>set", "update"] => ("=/>set update", "Consulta la política de activación tras actualizar."),
        ["=/>exec"] => ("=/>exec", "Diagnóstico Cargo aislado, exclusivo del Owner principal; los argumentos no se conservan."),
        ["=/>eval"] => ("=/>eval", "Eval Rust aislado, exclusivo de owners globales; el código no se conserva en la ayuda."),
        ["=/>update"] => ("=/>update", "Descarga y verifica una revisión de alpha. Con restart automático y una revisión pendiente, reinicia conservando la sesión; si falla, mantiene la versión activa."),
        ["=/>restart"] => ("=/>restart", "Reinicia el runtime y activa la revisión verificada preparada, conservando la sesión."),
        ["=/>reload"] => ("=/>reload", "Reconecta el socket actual sin activar un binario diferente."),
        ["=/>status", "bot"] => ("=/>status", "Consulta la activación efectiva del bot en el chat, incluso cuando está apagado."),
        ["=/>status", "server"] => ("=/>status", "Consulta el estado operativo local del runtime, sin inventario de procesos."),
        ["=/>status", "vault"] => ("=/>status", "Consulta el estado de salud de Vault-Matter incluido en Status, sin credenciales."),
        ["=/>status", "device"] => ("=/>status", "Consulta el dispositivo estimado del mensaje original o citado."),
        ["=/>status", "capture"] => ("=/>status", "Estado de Capture; diagnóstico detallado solo al Owner global verificado por privado."),
        ["=/>status" | "=/>estado", "--mod" | "mod" | "socket"] => ("=/>status", "Consulta el estado del socket actual, sujeto a permisos."),
        ["=/>status" | "=/>estado", "--global" | "global"] => ("=/>status", "Consulta el estado general disponible; no modifica la configuración."),
        ["=/>status" | "=/>estado"] | ["=/>status" | "=/>estado", "chat"] => ("=/>status", "Consulta el estado del chat actual."),
        ["=/>bot", "on" | "off" | "inherit"] => ("=/>bot", "Cambia el estado de activación del chat actual: on activa, off desactiva, inherit hereda el valor aplicable. Requiere permiso."),
        ["=/>bot"] => ("=/>bot", "Consulta la activación del bot en el ámbito actual."),
        ["=/>anti", "audit"] => ("=/>anti", "Consulta los contadores pasivos de auditoría, sin ejecutar moderación."),
        ["=/>anti", "--mod" | "--global" | "--chat"] => ("=/>anti", "Consulta las reglas anti del ámbito indicado; no las modifica."),
        ["=/>anti"] => ("=/>anti", "Consulta los filtros anti del chat."),
        ["=/>set", "anti", "link", "on" | "off" | "inherit"] => ("=/>set anti link", "Configura la activación del filtro de enlaces del ámbito actual."),
        ["=/>set", "anti", "link", "add" | "del" | "remove", ..] => {
            return Some(HelpContext { family: "=/>set anti link", command: format!("=/>set anti link {} [argumentos reservados]", words[3]), detail: "Modifica la lista de dominios del filtro de enlaces según la operación indicada. No activa el filtro por sí sola. Los valores libres no se conservan en la ayuda de respuesta." });
        }
        ["=/>set", "style", "matter" | "none" | "inherit"] => ("=/>set style", "Configura el estilo visual o herencia del ámbito actual."),
        ["=/>set", "lang", "es" | "en"] => ("=/>set lang", "Configura el idioma de presentación en español o inglés."),
        _ => {
            let family = match words.as_slice() {
                ["=/>test", ..] => "=/>test",
                ["=/>ping", ..] => "=/>ping",
                ["=/>menu" | "=/>menú", ..] => "=/>menu",
                ["=/>status" | "=/>estado", ..] => "=/>status",
                ["=/>bot", ..] => "=/>bot",
                ["=/>anti", ..] => "=/>anti",
                ["=/>set", "anti", "link", ..] => "=/>set anti link",
                ["=/>set", "anti", ..] => "=/>set anti",
                ["=/>set", "style", ..] => "=/>set style",
                ["=/>set", "lang", ..] => "=/>set lang",
                ["=/>set", "menu", ..] => "=/>set menu",
                ["=/>set", "ping", ..] => "=/>set ping",
                ["=/>set", "update", ..] => "=/>set update",
                ["=/>set", "alerts", ..] => "=/>set alerts",
                ["=/>set", ..] => "=/>set",
                // Sensitive operations and arbitrary command text are excluded.
                _ => return None,
            };
            return Some(HelpContext { family, command: format!("{family} [argumentos no conservados]"), detail: "" });
        }
    };
    Some(HelpContext { family, command: words.join(" "), detail })
}

#[derive(Default)]
struct Cache {
    entries: VecDeque<(Instant, String, String, HelpContext)>,
}
impl Cache {
    fn put(&mut self, now: Instant, chat: &str, id: &str, help: HelpContext) {
        self.entries.retain(|(at, c, i, _)| now.saturating_duration_since(*at) < TTL && !(c == chat && i == id));
        while self.entries.len() >= LIMIT { self.entries.pop_front(); }
        self.entries.push_back((now, chat.to_owned(), id.to_owned(), help));
    }

    fn get(&mut self, now: Instant, chat: &str, id: &str) -> Option<HelpContext> {
        self.entries.retain(|(at, _, _, _)| now.saturating_duration_since(*at) < TTL);
        self.entries.iter().rev().find(|(_, c, i, _)| c == chat && i == id).map(|(_, _, _, help)| help.clone())
    }
}

fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Cache::default()))
}

pub fn remember(chat: &str, text: &str, sent: &WaMessage) {
    if sent.key.from_me != Some(true) || sent.key.remote_jid.as_deref() != Some(chat) { return; }
    let Some(id) = sent.key.id.as_deref().filter(|id| !id.is_empty() && id.len() <= 256 && !id.chars().any(char::is_control)) else { return; };
    let Some(help) = describe(text) else { return; };
    if let Ok(mut cache) = cache().lock() { cache.put(Instant::now(), chat, id, help); }
}

pub fn lookup(message: &WaMessage, text: &str, chat: &str) -> Option<HelpContext> {
    if !matches!(text.trim(), "=/>help" | "=/>h" | "=/>ayuda") { return None; }
    let proto = message.message.as_ref()?;
    if proto.protocol_message.is_some() { return None; }
    let context = proto.extended_text_message.as_ref()?.context_info.as_ref()?;
    if context.remote_jid.as_deref().is_some_and(|remote| remote != chat) || context.quoted_message.is_none() { return None; }
    let id = context.stanza_id.as_deref()?;
    cache().lock().ok()?.get(Instant::now(), chat, id)
}

pub async fn send<E>(
    trace: &Trace, chat: &str, text: &str, kind: &str, duration: Duration,
    future: impl Future<Output = Result<WaMessage, E>>,
) -> Result<Result<WaMessage, E>, tokio::time::error::Elapsed> {
    let result = trace.send(kind, duration, future).await;
    if let Ok(Ok(sent)) = &result { remember(chat, text, sent); }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_variants_and_private_arguments() {
        let row = describe("=/>test row").unwrap();
        assert_eq!(row.family, "=/>test");
        assert!(row.render("").contains("=/>test ack row audio"));
        assert!(!row.render("").contains("HTML experimental"));
        assert!(!row.render("").contains("ack legacy"));
        assert!(!row.render("").contains("ack ui"));
        let legacy = describe("=/>test row legacy").unwrap().render("");
        assert!(legacy.contains("=/>test ack legacy audio"));
        assert!(!legacy.contains("=/>test ack row audio"));
        assert!(!describe("=/>test ack row").unwrap().render("").contains("legacy"));
        let ping = describe("=/>ping 4").unwrap();
        assert!(ping.render("").contains("Nivel 4"));
        assert!(ping.render("").contains("=/>ping 4"));
        let private = describe("=/>set anti link add secret.example").unwrap();
        assert!(!private.render("").contains("secret.example"));
        assert!(describe("=/>codex private token").is_none());
    }

    #[test]
    fn response_ids_are_chat_scoped_and_expire() {
        let now = Instant::now();
        let mut cache = Cache::default();
        let row = describe("=/>test row").unwrap();
        cache.put(now, "group-a", "id-1", row.clone());
        assert_eq!(cache.get(now, "group-a", "id-1"), Some(row));
        assert!(cache.get(now, "group-b", "id-1").is_none());
        assert!(cache.get(now, "group-a", "other").is_none());
        assert!(cache.get(now + TTL, "group-a", "id-1").is_none());
    }
}
