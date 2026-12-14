const { test } = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { createHash } = require('node:crypto');

const root = join(__dirname, '../public');
const moduleBytes = new WebAssembly.Module(readFileSync(join(root, 'game.wasm')));
function game() {
  const api = new WebAssembly.Instance(moduleBytes).exports;
  function frame(buttons = 0, x = 310, y = 72, w = 512, h = 288) {
    const ptr = api.frame(1 / 60, w, h, buttons, x, y);
    const pixels = Buffer.from(api.memory.buffer, ptr, w * h * 4);
    return createHash('sha256').update(pixels).digest('hex');
  }
  function load(data) {
    const ptr = api.input_buffer(data.length);
    new Uint8Array(api.memory.buffer, ptr, data.length).set(data);
    return api.play_custom();
  }
  return { api, frame, load };
}

test('all six original missions match their editor previews, restart and return to the menu', () => {
  const { api, frame } = game();
  const previews = game();
  const names = ['Tutorial Level', 'alley', 'hotel', 'maze2', 'diner', 'Big run'];
  const scenes = new Set();
  for (const [i, name] of names.entries()) {
    frame();
    frame(16, 80, 125 + 20 * i);
    assert.equal(api.mode(), 1);
    const first = frame();
    scenes.add(first);
    assert.equal(previews.load(readFileSync(join(root, 'assets/levels', name + '.json'))), 1);
    assert.equal(previews.frame(), first);
    frame(4);
    frame(128);
    assert.equal(frame(), first);
    frame(64);
    assert.equal(api.mode(), 0);
  }
  assert.equal(scenes.size, names.length);
  assert.equal(previews.load(Buffer.from('{}')), 0);
});

test('generated JSON, seeded links and Random open the same playable map', () => {
  const { api, frame } = game();
  const preview = game();
  function generated(seed) {
    const ptr = preview.api.generate_json(seed);
    return Buffer.from(new Uint8Array(preview.api.memory.buffer, ptr, preview.api.json_len()));
  }
  function playfield(instance) {
    // The right HUD panel shows the seed during Random and keys in a custom map.
    const ptr = instance.frame(1 / 60, 512, 288, 0, 310, 72);
    return Buffer.from(new Uint8Array(instance.memory.buffer, ptr + 512 * 30 * 4, 512 * 258 * 4));
  }
  for (const seed of [0, 42, 0xffffffff]) {
    const json = generated(seed);
    assert.equal(JSON.parse(json).name, 'Seed ' + seed);
    assert.deepEqual(generated(seed), json);
    assert.equal(preview.load(json), 1);
    api.init_seed(seed, 1);
    assert.equal(api.active_seed(), seed);
    assert.ok(playfield(api).equals(playfield(preview.api)));
  }
  frame(64);
  assert.equal(api.active_seed(), -1);
  api.init_seed(42, 0);
  frame(16, 80, 245);
  assert.equal(api.active_seed(), 42);
  const first = frame();
  frame(4);
  frame(128);
  assert.equal(frame(), first);
  frame(16384);
  assert.equal(api.active_seed(), 43);
  assert.notEqual(frame(), first);
  frame(8192 | 256);
  assert.equal(api.mode(), 2);
  frame(8192 | 16, 256, 164);
  assert.equal(api.active_seed(), 44);
  assert.equal(api.mode(), 1);
});

test('keyboard, pause, blur, fire, touch, sound and canvas resize', () => {
  const { api, frame } = game();
  frame(32);
  for (let i = 0; i < 30; i++) api.frame(1 / 60, 512, 288, 0, 310, 72);
  frame(16);
  assert.ok(api.sounds() & 1);
  const paused = frame(2048);
  assert.equal(api.mode(), 2);
  assert.equal(frame(4), paused);
  frame(256);
  assert.equal(api.mode(), 1);
  const portrait = frame(8192 | 4096 | 16 | 4, 120, 0, 320, 600);
  assert.notEqual(portrait, paused);
  frame(512 | 1024);
  assert.equal(api.actions(), 6);
  assert.equal(api.sounds(), 0);
  frame(64);
  frame(16, 386, 18);
  assert.ok(api.actions() & 1);
});

test('all original sound clips are present and individually addressable', () => {
  const { api } = game();
  for (let id = 0; id < 16; id++) {
    const wav = Buffer.from(api.memory.buffer, api.wav(id), api.wav_len(id));
    assert.equal(wav.toString('ascii', 0, 4), 'RIFF');
    assert.equal(wav.toString('ascii', 8, 12), 'WAVE');
    assert.ok(api.volume(id) > 0 && api.volume(id) <= 1);
  }
});
