#!/usr/bin/env python3
"""Convert Clickteam Fusion MFU ARRAY (.arr) level files to browser JSON."""

import json
import math
import struct
from pathlib import Path


HEADER = struct.Struct('<10sHHIIII')
LENGTH = struct.Struct('<I')
DYNAMIC_LAYERS = {
    'Tile_Player_Start': 'player',
    'Tile_Enemy': 'enemies',
    'Tile_Message': 'messages',
    'Tile_Teleporter': 'teleporters',
}
ROOT = Path(__file__).resolve().parents[1]


def classify_tile(name: str) -> str:
    if name.startswith('Tile_Floor_'):
        return 'floors'
    if name.startswith('Tile_Item_'):
        return 'items'
    if name.startswith('Tile_Door') or name in {
        'Tile_Window', 'Tile_Wall', 'Tile_Destructible Wall', 'Tile_Invisible Wall',
    }:
        return 'walls'
    return DYNAMIC_LAYERS.get(name, 'furniture')


def parse_arr(filepath: Path) -> dict:
    data = filepath.read_bytes()
    if len(data) < HEADER.size:
        raise ValueError(f'{filepath}: truncated array header')
    magic, version, revision, width, rows, depth, flags = HEADER.unpack_from(data)
    if magic != b'MFU ARRAY\x00' or (version, revision) != (2, 0) or not flags & 2:
        raise ValueError(f'{filepath}: unsupported MFU text array header')
    # Each Z plane contains rows of object records. X varies fastest on disk.
    # The first row of plane 0 stores the number of objects in each other plane.
    if width < max(5, depth) or depth < 2 or rows == 0:
        raise ValueError(f'{filepath}: invalid level array dimensions {width}x{rows}x{depth}')
    total = width * rows * depth
    pos = HEADER.size
    if total * LENGTH.size > len(data) - pos:
        raise ValueError(f'{filepath}: truncated array for the declared dimensions')

    cells = []
    for index in range(total):
        if pos + LENGTH.size > len(data):
            raise ValueError(f'{filepath}: truncated length at cell {index}')
        units, = LENGTH.unpack_from(data, pos)
        pos += LENGTH.size
        end = pos + units * 2
        if end > len(data):
            raise ValueError(f'{filepath}: truncated string at cell {index}')
        cells.append(data[pos:end].decode('utf-16-le') if units else '')
        pos = end
    if pos != len(data):
        raise ValueError(f'{filepath}: trailing bytes after the declared array')

    layers = {name: [] for name in (
        'floors', 'items', 'walls', 'furniture', 'player', 'enemies', 'messages', 'teleporters',
    )}
    for plane in range(1, depth):
        placed = 0
        for row in range(rows):
            offset = (plane * rows + row) * width
            name, x, y, rotation, text = cells[offset:offset + 5]
            if not name:
                if any(cells[offset:offset + width]):
                    raise ValueError(f'{filepath}: unnamed object at layer {plane}, row {row}')
                continue
            try:
                obj = {'x': int(x), 'y': int(y), 'type': name}
                angle = float(rotation or 0)
                if not math.isfinite(angle):
                    raise ValueError('non-finite angle')
                if angle:
                    obj['rotation'] = int(angle) if angle.is_integer() else angle
            except ValueError as exc:
                raise ValueError(f'{filepath}: invalid position or rotation at layer {plane}, row {row}') from exc
            if text.strip():
                obj['text'] = text.strip()
            layers[classify_tile(name)].append(obj)
            placed += 1
        if placed != int(cells[plane] or 0):
            raise ValueError(f'{filepath}: layer {plane} declares {cells[plane]} objects, found {placed}')

    if len(layers['player']) != 1:
        raise ValueError(f"{filepath}: expected one player start, found {len(layers['player'])}")
    objects = [obj for layer in layers.values() for obj in layer]
    return {
        'name': filepath.stem, 'tileSize': 16, 'layers': layers,
        'bounds': {
            'minX': min(obj['x'] for obj in objects), 'minY': min(obj['y'] for obj in objects),
            'maxX': max(obj['x'] for obj in objects), 'maxY': max(obj['y'] for obj in objects),
        },
    }


def main():
    output_dir = ROOT / 'browser' / 'public' / 'assets' / 'levels'
    output_dir.mkdir(parents=True, exist_ok=True)
    sources = sorted((ROOT / 'levels').glob('*.arr'))
    if not sources:
        raise SystemExit('No .arr files found in levels/')
    for source in sources:
        level = parse_arr(source)
        destination = output_dir / f'{source.stem}.json'
        destination.write_text(json.dumps(level, separators=(',', ':')), encoding='utf-8')
        print(f"{destination.name}: {len(level['layers']['enemies'])} enemies")


if __name__ == '__main__':
    main()
