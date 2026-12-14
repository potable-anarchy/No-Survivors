// The native and browser hosts use the same input mask and Rust framebuffer.
interface Game {
  memory: WebAssembly.Memory;
  frame(dt: number, width: number, height: number, buttons: number, x: number, y: number): number;
  mode(): number;
  init_seed(seed: number, play: number): void;
  active_seed(): number;
  actions(): number;
  sounds(): number;
  wav(id: number): number;
  wav_len(id: number): number;
  volume(id: number): number;
  input_buffer(length: number): number;
  play_custom(): number;
}

const LEFT = 1, RIGHT = 2, UP = 4, DOWN = 8, FIRE = 16;
const ENTER = 32, MENU = 64, RETRY = 128, PAUSE = 256;
const MUTE = 512, FULLSCREEN = 1024, BLUR = 2048, TOUCH_AIM = 4096, TOUCH = 8192;
const NEW_MAP = 16384;
const keys: Record<string, number> = {
  KeyA: LEFT, ArrowLeft: LEFT, KeyD: RIGHT, ArrowRight: RIGHT,
  KeyW: UP, ArrowUp: UP, KeyS: DOWN, ArrowDown: DOWN,
  Enter: ENTER, NumpadEnter: ENTER, Escape: MENU, KeyR: RETRY,
  KeyP: PAUSE, KeyM: MUTE, KeyF: FULLSCREEN, KeyN: NEW_MAP,
};

const canvas = document.querySelector<HTMLCanvasElement>('#game')!;
const loading = document.getElementById('status')!;
const touch = document.getElementById('touch')!;
const notice = document.getElementById('notice')!;
let noticeTimer = 0;

function notify(text: string) {
  clearTimeout(noticeTimer);
  notice.textContent = text;
  notice.hidden = false;
  noticeTimer = window.setTimeout(() => { notice.hidden = true; }, 2500);
}

async function fullscreen() {
  try {
    if (document.fullscreenElement) await document.exitFullscreen();
    else await document.documentElement.requestFullscreen();
  } catch {
    notify('Fullscreen is unavailable in this browser.');
  }
}

function fail(error: unknown) {
  canvas.hidden = touch.hidden = true;
  loading.hidden = false;
  document.getElementById('message')!.textContent =
    error instanceof Error ? error.message : 'The game could not start.';
  document.getElementById('recovery')!.hidden = false;
}

// Start Web Audio only inside a user gesture. Decode each embedded WAV once.
// decodeAudioData takes ownership, so pass a copy, never the WASM memory itself.
function createAudio(game: Game) {
  let context: AudioContext | undefined;
  let master: GainNode | undefined;
  let muted = false;
  const clips = new Map<number, Promise<AudioBuffer | null>>();

  function unlock() {
    if (!window.AudioContext) return;
    try {
      if (!context) {
        context = new AudioContext();
        master = context.createGain();
        master.connect(context.destination);
      }
      if (context.state !== 'running') void context.resume().catch(() => {});
    } catch {
      // Some webviews block audio even after interaction. Keep the game playable.
    }
  }

  function play(mask: number, silent: boolean) {
    const audio = context;
    const output = master;
    if (!audio || !output) return;
    if (muted !== silent) {
      muted = silent;
      output.gain.value = muted ? 0 : 1;
    }
    if (muted || !mask) return;
    for (let id = 0; id < 16; id++) {
      if (!(mask & (1 << id))) continue;
      if (!clips.has(id)) {
        const ptr = game.wav(id);
        const length = game.wav_len(id);
        const wav = game.memory.buffer.slice(ptr, ptr + length);
        clips.set(id, audio.decodeAudioData(wav).catch(() => null));
      }
      void clips.get(id)!.then(buffer => {
        if (!buffer || muted || document.hidden) return;
        const source = audio.createBufferSource();
        source.buffer = buffer;
        const gain = audio.createGain();
        gain.gain.value = game.volume(id);
        source.connect(gain).connect(output);
        source.start();
      });
    }
  }
  return { unlock, play };
}

class Stick {
  readonly ring: HTMLElement;
  readonly knob: HTMLElement;
  pointer: number | null = null;
  private x = 0;
  private y = 0;
  dx = 0;
  dy = 0;

  constructor(id: string) {
    this.ring = document.getElementById(id)!;
    this.knob = this.ring.querySelector('i')!;
  }

  start(event: PointerEvent) {
    if (this.pointer !== null) return;
    this.pointer = event.pointerId;
    this.x = event.clientX;
    this.y = event.clientY;
    this.ring.style.left = this.x - this.ring.offsetWidth / 2 + 'px';
    this.ring.style.top = this.y - this.ring.offsetHeight / 2 + 'px';
  }

  update(event: PointerEvent) {
    const x = event.clientX - this.x;
    const y = event.clientY - this.y;
    const distance = Math.hypot(x, y);
    const radius = this.ring.offsetWidth / 2;
    const scale = Math.max(1, radius, distance);
    this.dx = distance < 7 ? 0 : x / scale;
    this.dy = distance < 7 ? 0 : y / scale;
    this.knob.style.transform = `translate(${this.dx * radius}px, ${this.dy * radius}px)`;
  }

  reset() {
    this.pointer = null;
    this.dx = this.dy = 0;
    this.knob.style.transform = this.ring.style.left = this.ring.style.top = '';
  }
}

function bindInput(game: Game, unlock: () => void) {
  const movement = new Stick('move');
  const aim = new Stick('aim');
  const held = new Set<string>();
  let touchDevice = matchMedia('(pointer: coarse)').matches;
  let firePointer: number | null = null;
  let pressed = 0;
  let x = -1, y = -1;

  function syncMode() {
    const playing = game.mode() === 1;
    canvas.classList.toggle('playing', playing);
    touch.hidden = !playing || !touchDevice;
    if (!playing && movement.pointer !== null) movement.reset();
    if (!playing && aim.pointer !== null) aim.reset();
  }

  function release() {
    held.clear();
    firePointer = null;
    movement.reset();
    aim.reset();
    pressed = BLUR;
  }

  window.addEventListener('blur', release);
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) release();
  });
  window.addEventListener('keydown', event => {
    const code = keys[event.code];
    if (!code || event.ctrlKey || event.metaKey || event.altKey) return;
    event.preventDefault();
    if (event.repeat) return;
    unlock();
    held.add(event.code);
    pressed |= code;
  });
  window.addEventListener('keyup', event => held.delete(event.code));

  function point(event: PointerEvent) {
    const rect = canvas.getBoundingClientRect();
    x = (event.clientX - rect.left) * canvas.width / rect.width;
    y = (event.clientY - rect.top) * canvas.height / rect.height;
  }

  canvas.addEventListener('contextmenu', event => event.preventDefault());
  canvas.addEventListener('pointerdown', event => {
    if (event.button !== 0) return;
    unlock();
    canvas.setPointerCapture(event.pointerId);
    touchDevice = event.pointerType === 'touch';
    syncMode();
    if (touchDevice && game.mode() === 1) {
      (event.clientX < innerWidth / 2 ? movement : aim).start(event);
    } else if (firePointer === null) {
      point(event);
      firePointer = event.pointerId;
      pressed |= FIRE;
    }
  });
  canvas.addEventListener('pointermove', event => {
    if (movement.pointer === event.pointerId) movement.update(event);
    else if (aim.pointer === event.pointerId) aim.update(event);
    else if (event.pointerType !== 'touch' || firePointer === event.pointerId) point(event);
  });

  function pointerEnd(event: PointerEvent) {
    if (movement.pointer === event.pointerId) movement.reset();
    if (aim.pointer === event.pointerId) aim.reset();
    if (firePointer === event.pointerId) firePointer = null;
  }
  canvas.addEventListener('pointerup', unlock);
  canvas.addEventListener('pointerup', pointerEnd);
  canvas.addEventListener('pointercancel', pointerEnd);
  canvas.addEventListener('lostpointercapture', pointerEnd);
  for (const [id, code] of Object.entries({ pause: PAUSE, retry: RETRY, menu: MENU })) {
    document.getElementById(id)!.addEventListener('click', () => {
      unlock();
      pressed |= code;
    });
  }

  function read() {
    // Latch even a down/up pair that happened entirely between two frames.
    let buttons = pressed | (touchDevice ? TOUCH : 0);
    pressed = 0;
    for (const key of held) buttons |= keys[key];
    if (firePointer !== null) buttons |= FIRE;
    const { dx, dy } = movement;
    if (Math.abs(dx) > Math.abs(dy) * 0.42) buttons |= dx > 0 ? RIGHT : LEFT;
    if (Math.abs(dy) > Math.abs(dx) * 0.42) buttons |= dy > 0 ? DOWN : UP;
    if (aim.dx || aim.dy) {
      return { buttons: buttons | FIRE | TOUCH_AIM, x: 120 * aim.dx, y: 120 * aim.dy };
    }
    return { buttons, x, y };
  }
  return { read, syncMode };
}

function resize() {
  const aspect = innerWidth / innerHeight;
  const width = Math.max(320, Math.min(768, Math.round(288 * aspect)));
  const height = Math.max(288, Math.min(600, Math.round(320 / aspect)));
  canvas.width = width;
  canvas.height = height;
  // Fit the viewport exactly, except beyond the game's supported aspect range.
  canvas.style.width = Math.min(innerWidth, innerHeight * 768 / 288) + 'px';
  canvas.style.height = Math.min(innerHeight, innerWidth * 600 / 320) + 'px';
}

function initialLevel(game: Game) {
  const params = new URLSearchParams(location.search);
  const seed = params.has('test') ? null : params.get('seed');
  if (seed !== null && (!/^\d+$/.test(seed) || Number(seed) > 4294967295)) {
    throw new Error('Enter a seed from 0 to 4294967295.');
  }
  game.init_seed(seed === null ? crypto.getRandomValues(new Uint32Array(1))[0] : Number(seed),
    seed === null ? 0 : 1);
  if (!params.has('test')) return;
  const json = sessionStorage.getItem('no-survivors:test');
  if (!json) throw new Error('Open a level in the editor and select TEST to preview it.');
  const data = new TextEncoder().encode(json);
  const ptr = game.input_buffer(data.length);
  new Uint8Array(game.memory.buffer, ptr, data.length).set(data);
  if (!game.play_custom()) throw new Error('Cannot play this level. Check the layout and player start in the editor.');
}

async function start() {
  const context = canvas.getContext('2d', { alpha: false });
  if (!context) throw new Error('This browser does not support the game canvas.');
  const response = await fetch('./game.wasm');
  if (!response.ok) throw new Error(`Cannot load the game (HTTP ${response.status}).`);
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
  const game = instance.exports as unknown as Game;
  initialLevel(game);
  let linkedSeed = game.active_seed();
  const audio = createAudio(game);
  const input = bindInput(game, audio.unlock);
  window.addEventListener('resize', resize);
  resize();
  let previous = performance.now();
  let image: ImageData | undefined;

  function draw(now: number) {
    try {
      const dt = Math.max(0, Math.min((now - previous) / 1000, 0.1));
      previous = now;
      const { buttons, x, y } = input.read();
      const { width, height } = canvas;
      const ptr = game.frame(dt, width, height, buttons, x, y);
      // Both a resize and memory.grow can invalidate a previous view.
      const buffer = game.memory.buffer;
      if (!image || image.data.buffer !== buffer || image.data.byteOffset !== ptr
          || image.width !== width || image.height !== height) {
        image = new ImageData(new Uint8ClampedArray(buffer, ptr, width * height * 4), width, height);
      }
      context!.putImageData(image, 0, 0);
      if (canvas.hidden) {
        loading.hidden = true;
        canvas.hidden = false;
      }
      input.syncMode();
      const seed = game.active_seed();
      if (seed !== linkedSeed) {
        // A copied URL should reopen the layout currently on the screen.
        linkedSeed = seed;
        const url = new URL(location.href);
        url.searchParams.delete('test');
        if (seed < 0) url.searchParams.delete('seed');
        else url.searchParams.set('seed', String(seed));
        history.replaceState(null, '', url);
      }
      const actions = game.actions();
      if (actions & 1) location.assign('./editor.html');
      if (actions & 2) void fullscreen();
      audio.play(game.sounds(), !!(actions & 4));
      requestAnimationFrame(draw);
    } catch (error) {
      fail(error);
    }
  }
  draw(previous);
}

void start().catch(fail);
export {};
