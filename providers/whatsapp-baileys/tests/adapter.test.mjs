// Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
import test from 'node:test';
import assert from 'node:assert/strict';
import { createServer } from 'node:net';
import { EventEmitter } from 'node:events';
import { signFrame, frameFromMessage, parseAck, requestControl, attachMatterAdapter } from '../src/adapter.mjs';

const jid = '5215512345678@s.whatsapp.net';
const config = { ownerJid: jid, actorId: 'owner', socketId: 'socket-1', port: 39829,
  key: Buffer.from(Array.from({ length: 32 }, (_, i) => i + 1)) };
const event = (text = '=/>status') => ({ key: { fromMe: true, remoteJid: jid, id: 'msg-1' },
  message: { conversation: text }, messageTimestamp: Math.floor(Date.now() / 1000) });

test('matches existing Rust HMAC vector byte for byte', () => {
  const frame = { version: 1, socket_id: 'socket-1', actor_id: 'owner', owner_jid: jid,
    chat_jid: jid, message_id: 'msg-1', text: '=/>status', from_me: true, timestamp: 1794873600 };
  assert.equal(signFrame(frame, config.key), '747dc915a2734e90d1f2042cc42df7e360f848efcacda76baa8f27925b3124c7');
});

test('admits only fresh exact self-chat reads', () => {
  assert.ok(frameFromMessage(event(), config, jid));
  assert.ok(frameFromMessage(event('=/>menu classic'), config, jid));
  for (const text of ['=/>menu web', '=/>restart', '=/>provider baileys', '=/>set owner', '#ping']) {
    assert.equal(frameFromMessage(event(text), config, jid), null);
  }
  assert.equal(frameFromMessage(event(), config, '123456@lid'), null);
  for (const patch of [{ fromMe: false }, { remoteJid: '123@g.us' }, { id: '' }, { participant: '123@lid' }]) {
    const msg = event(); Object.assign(msg.key, patch);
    assert.equal(frameFromMessage(msg, config, jid), null);
  }
  const stale = event(); stale.messageTimestamp -= 121;
  assert.equal(frameFromMessage(stale, config, jid), null);
  const edited = event(); edited.message.protocolMessage = {};
  assert.equal(frameFromMessage(edited, config, jid), null);
});

test('strict ACK rejects contradictory and oversized responses', () => {
  assert.equal(parseAck(Buffer.from('{"ok":true,"outcome":"duplicate"}')).outcome, 'duplicate');
  for (const raw of ['{}', 'null', '{"ok":true,"outcome":"denied"}',
    '{"ok":true,"outcome":"applied","unknown":1}', 'x'.repeat(16385)]) {
    assert.throws(() => parseAck(Buffer.from(raw)));
  }
});

test('real loopback TCP uses EOF framing and reads response', async () => {
  const frame = frameFromMessage(event(), config, jid);
  const server = createServer({ allowHalfOpen: true }, client => {
    const chunks = [];
    client.on('data', chunk => chunks.push(chunk));
    client.on('end', () => {
      assert.deepEqual(JSON.parse(Buffer.concat(chunks)), frame);
      client.end('{"ok":true,"outcome":"applied","message":"OK"}');
    });
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  try {
    assert.equal((await requestControl(frame, server.address().port)).message, 'OK');
  } finally { await new Promise(resolve => server.close(resolve)); }
});

test('socket adapter never replies to history, duplicate, denied or ignored', async () => {
  const ev = new EventEmitter(), sent = [];
  let calls = 0, outcome = 'applied';
  const socket = { user: { id: jid.replace('@', ':12@') }, ev,
    sendMessage: async (...args) => sent.push(args) };
  const stop = attachMatterAdapter(socket, config, { request: async () => {
    calls++; return { ok: outcome !== 'denied', outcome, message: 'OK' };
  } });
  const tick = () => new Promise(resolve => setImmediate(resolve));
  ev.emit('messages.upsert', { type: 'append', messages: [event()] }); await tick();
  assert.equal(calls, 0);
  for (const result of ['applied', 'duplicate', 'ignored', 'denied']) {
    outcome = result;
    ev.emit('messages.upsert', { type: 'notify', messages: [event()] }); await tick();
  }
  assert.equal(calls, 4);
  assert.deepEqual(sent, [[jid, { text: 'OK' }]]);
  stop();
  ev.emit('messages.upsert', { type: 'notify', messages: [event()] }); await tick();
  assert.equal(calls, 4);
});
