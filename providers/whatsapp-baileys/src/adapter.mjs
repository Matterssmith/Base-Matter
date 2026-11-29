// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
// Experimental adapter. No credentials, pairing, persistence or connection bootstrap.
import { createHmac } from 'node:crypto';
import { createConnection } from 'node:net';

const LIMIT = 16_384;
const DOMAIN = Buffer.from('Base-Matter:WhatsApp-Control:v1\0');
const PN = /^[1-9][0-9]{5,19}@s\.whatsapp\.net$/;
const ID = /^[A-Za-z0-9_-]{1,128}$/;
const READ_ONLY = new Set(['=/>status', '=/>menu classic', '=/>menú classic']);
const ACK_FIELDS = new Set(['ok', 'outcome', 'message', 'menu_mode', 'menu_items', 'global_owner_verified', 'response_style']);

function keyBytes(value) {
  if (!Buffer.isBuffer(value) || value.length !== 32 || value.every(x => x === 0)) {
    throw new Error('Invalid bridge key');
  }
  return value;
}

export function signFrame(frame, key) {
  const mac = createHmac('sha256', keyBytes(key)).update(DOMAIN);
  for (const value of [String(frame.version), frame.socket_id, frame.actor_id,
    frame.owner_jid, frame.chat_jid, frame.message_id, frame.text]) {
    const bytes = Buffer.from(value, 'utf8');
    const size = Buffer.alloc(4);
    size.writeUInt32BE(bytes.length);
    mac.update(size).update(bytes);
  }
  const tail = Buffer.alloc(9);
  tail[0] = frame.from_me ? 1 : 0;
  tail.writeBigInt64BE(BigInt(frame.timestamp), 1);
  return mac.update(tail).digest('hex');
}

function validateConfig(config) {
  if (!config || typeof config.ownerJid !== 'string' || !PN.test(config.ownerJid) ||
      typeof config.socketId !== 'string' || !ID.test(config.socketId) ||
      typeof config.actorId !== 'string' || !ID.test(config.actorId) || !Number.isInteger(config.port) ||
      config.port < 1024 || config.port > 65535) {
    throw new Error('Invalid isolated bridge configuration');
  }
  keyBytes(config.key);
}

function timestampOf(value) {
  if (typeof value === 'number') return value;
  if (typeof value === 'bigint' || (value && typeof value.toNumber === 'function')) {
    return Number(typeof value === 'bigint' ? value : value.toNumber());
  }
  return NaN;
}

export function frameFromMessage(message, config, connectedJid, now = Math.floor(Date.now() / 1000)) {
  validateConfig(config);
  // The connected identity must be independently obtained from the authenticated
  // socket. Reject LID/PN ambiguity, groups, third-party and quoted/edited payloads.
  if (connectedJid !== config.ownerJid) return null;
  const k = message?.key;
  if (!k || k.fromMe !== true || k.remoteJid !== config.ownerJid ||
      (k.participant != null && k.participant !== config.ownerJid) ||
      typeof k.id !== 'string' || !k.id || Buffer.byteLength(k.id) > 256 ||
      /\p{Cc}/u.test(k.id)) return null;
  const content = message.message;
  if (!content || Object.keys(content).some(name =>
    !['conversation', 'extendedTextMessage', 'messageContextInfo'].includes(name))) return null;
  if (typeof content.conversation === 'string' && content.extendedTextMessage != null) return null;
  const text = content.conversation ?? content.extendedTextMessage?.text;
  if (!READ_ONLY.has(text)) return null;
  const timestamp = timestampOf(message.messageTimestamp);
  if (!Number.isSafeInteger(timestamp) || !Number.isSafeInteger(now) ||
      Math.abs(now - timestamp) > 120) return null;
  const frame = {
    version: 1, socket_id: config.socketId, actor_id: config.actorId,
    owner_jid: config.ownerJid, chat_jid: config.ownerJid,
    message_id: k.id, text, from_me: true, timestamp, signature: '',
  };
  frame.signature = signFrame(frame, config.key);
  return frame;
}

export function parseAck(bytes) {
  if (!Buffer.isBuffer(bytes) || bytes.length === 0 || bytes.length > LIMIT) {
    throw new Error('Invalid controller ACK size');
  }
  const value = JSON.parse(bytes.toString('utf8'));
  if (!value || Array.isArray(value) || typeof value !== 'object' ||
      Object.keys(value).some(k => !ACK_FIELDS.has(k)) ||
      !['applied', 'ignored', 'duplicate', 'denied'].includes(value.outcome) ||
      value.ok !== (value.outcome !== 'denied') ||
      (value.message !== undefined && (typeof value.message !== 'string' ||
        Buffer.byteLength(value.message) > LIMIT))) throw new Error('Invalid controller ACK');
  return value;
}

export function requestControl(frame, port) {
  if (!Number.isInteger(port) || port < 1024 || port > 65535) {
    return Promise.reject(new Error('Invalid loopback port'));
  }
  const payload = Buffer.from(JSON.stringify(frame));
  if (!payload.length || payload.length > LIMIT) return Promise.reject(new Error('Invalid frame size'));
  return new Promise((resolve, reject) => {
    const chunks = [];
    let length = 0, settled = false;
    const socket = createConnection({ host: '127.0.0.1', port, allowHalfOpen: true });
    const timer = setTimeout(() => finish(new Error('Controller deadline')), 5000);
    function finish(error, value) {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      socket.destroy();
      if (error) reject(error); else resolve(value);
    }
    socket.on('connect', () => socket.end(payload));
    socket.on('data', chunk => {
      length += chunk.length;
      if (length > LIMIT) finish(new Error('Controller ACK exceeds limit'));
      else chunks.push(chunk);
    });
    socket.on('end', () => {
      try { finish(null, parseAck(Buffer.concat(chunks))); }
      catch (error) { finish(error); }
    });
    socket.on('error', () => finish(new Error('Controller unavailable')));
    socket.on('close', () => finish(new Error('Controller closed without ACK')));
  });
}

// Receives an existing authenticated socket; never creates or pairs one.
// Use only with an isolated test socket and its independently provisioned controller.
export function attachMatterAdapter(socket, config, { request = requestControl, onError = () => {} } = {}) {
  validateConfig(config);
  if (!socket?.ev?.on || !socket.ev.off || typeof socket.sendMessage !== 'function') {
    throw new Error('Invalid Baileys socket');
  }
  const bound = { ...config, key: Buffer.from(config.key) };
  let closed = false, busy = false;
  function connectedJid() {
    const raw = socket.user?.id;
    // Baileys may append a device number to the authenticated PN.
    return typeof raw === 'string' ? raw.replace(/:\d+(?=@s\.whatsapp\.net$)/, '') : null;
  }
  async function handle(upsert) {
    if (closed || busy || upsert?.type !== 'notify' || !Array.isArray(upsert.messages)) return;
    busy = true;
    try {
      // No historical sync, no parallel dispatch and no unbounded queue.
      for (const message of upsert.messages.slice(0, 32)) {
        if (closed) break;
        const frame = frameFromMessage(message, bound, connectedJid());
        if (!frame) continue;
        const ack = await request(frame, bound.port);
        if (closed || connectedJid() !== bound.ownerJid) break;
        // The controller owns authorization and persistent replay protection.
        // Never send on ignored, denied or duplicate ACK, or invent a result.
        if (ack.ok === true && ack.outcome === 'applied' && typeof ack.message === 'string' &&
            ack.message && Buffer.byteLength(ack.message) <= LIMIT) {
          await socket.sendMessage(frame.chat_jid, { text: ack.message });
        }
      }
    } catch { onError('MATTER_BAILEYS_ADAPTER_ERROR'); }
    finally { busy = false; }
  }
  socket.ev.on('messages.upsert', handle);
  return () => {
    closed = true;
    socket.ev.off('messages.upsert', handle);
    bound.key.fill(0);
  };
}
