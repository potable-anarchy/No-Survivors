export interface LevelObject {
  x: number;
  y: number;
  type: string;
  rotation?: number;
  text?: string;
}

export interface LevelData {
  name: string;
  tileSize: number;
  bounds: {
    minX: number;
    minY: number;
    maxX: number;
    maxY: number;
  };
  layers: {
    floors: LevelObject[];
    items: LevelObject[];
    walls: LevelObject[];
    furniture: LevelObject[];
    player: LevelObject[];
    enemies: LevelObject[];
    messages: LevelObject[];
    teleporters: LevelObject[];
  };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function isLevelObject(value: unknown): value is LevelObject {
  return isRecord(value) && typeof value.type === 'string' && value.type.length > 0
    && Number.isFinite(value.x) && Number.isFinite(value.y)
    && (value.rotation === undefined || Number.isFinite(value.rotation))
    && (value.text === undefined || typeof value.text === 'string');
}

export function parseLevel(value: unknown): LevelData {
  if (!isRecord(value) || typeof value.name !== 'string' || value.tileSize !== 16
    || !isRecord(value.bounds) || !isRecord(value.layers)) {
    throw new Error('Invalid level header');
  }
  const { minX, minY, maxX, maxY } = value.bounds;
  if (typeof minX !== 'number' || typeof minY !== 'number'
    || typeof maxX !== 'number' || typeof maxY !== 'number'
    || ![minX, minY, maxX, maxY].every(Number.isFinite) || minX > maxX || minY > maxY) {
    throw new Error('Invalid level bounds');
  }
  for (const layer of ['floors', 'walls', 'furniture', 'items', 'player', 'enemies', 'messages', 'teleporters']) {
    const objects = value.layers[layer];
    if (!Array.isArray(objects) || !objects.every(isLevelObject)) {
      throw new Error(`Invalid level layer: ${layer}`);
    }
  }
  const level = value as unknown as LevelData;
  if (level.layers.player.length !== 1) throw new Error('A level needs one player start');
  return level;
}

export async function loadLevel(name: string, signal?: AbortSignal): Promise<LevelData> {
  const resp = await fetch(`./assets/levels/${encodeURIComponent(name)}.json`, { signal });
  if (!resp.ok) throw new Error(`Failed to load level: ${name}`);
  return parseLevel(await resp.json());
}
