#!/usr/bin/env python3
"""Read No Survivors' compiled Fusion art and PCM samples, including the tutorial.

The MFA's preview icon bank uses reduced colors and lacks late assets.
GameOffEditor.dat has the finished images, their animation lists and sounds.
Called by Cargo with its build output directory.
"""

import argparse
import json
from pathlib import Path
from struct import Struct, unpack_from
import zlib


def chunks(data):
    if data[32:36] != b'PAMU':
        raise ValueError("Expected a Unicode Fusion project")
    position = 48
    while position < len(data):
        kind, flags, length = unpack_from('<HHI', data, position)
        position += 8
        if not flags and kind in (0x2254, 0x2256, 0x2257, 0x6666, 0x6668):
            yield kind, data[position:position + length]
        position += length


def lz4(block, size):
    """Decode one raw LZ4 block from the trusted local project's image bank."""
    out = bytearray()
    position = 0

    def run_length(n):
        nonlocal position
        if n == 15:
            while True:
                more = block[position]
                position += 1
                n += more
                if more != 255:
                    break
        return n

    while position < len(block):
        token = block[position]
        position += 1
        n = run_length(token >> 4)
        out.extend(block[position:position + n])
        position += n
        if position == len(block):
            break
        distance, = unpack_from('<H', block, position)
        position += 2
        if not 0 < distance <= len(out):
            raise ValueError('Invalid LZ4 offset')
        for _ in range(run_length(token & 15) + 4):
            out.append(out[-distance])
    if len(out) != size:
        raise ValueError('Decoded image size mismatch')
    return out


def images(bank):
    count, = unpack_from('<I', bank)
    position = 4
    # Handle, reserved, checksum, references, payload bytes (incl. raw size),
    # dimensions, format/flags, padding, hot spot, action point, key, raw size.
    header = Struct('<I12xIHHH2xhh4x4xI')
    for _ in range(count):
        handle, length, w, h, flags, dx, dy, size = header.unpack_from(bank, position)
        if flags not in (0x8808, 0x9808) or size != w * h * 4:
            raise ValueError(f'Unsupported image format {flags:#x}')
        start = position + header.size
        position = start + length - 4
        rgba = lz4(bank[start:position], size)
        rgba[::4], rgba[2::4] = rgba[2::4], rgba[::4]
        yield handle - 1, w, h, dx, dy, rgba
    if position != len(bank):
        raise ValueError('Invalid image bank length')


def animations(banks):
    names = banks[0x2254].decode('utf-16-le').split('\0')
    positions = Struct('<I').iter_unpack(banks[0x2257])
    records = banks[0x2256]
    for name, (offset,) in zip(names, positions):
        size, length = unpack_from('<II', records, offset)
        obj = zlib.decompress(records[offset+8:offset+8+length])
        if len(obj) != size:
            raise ValueError(f'Bad object data for {name}')
        if b'SPRI' not in obj:
            continue
        base, = unpack_from('<H', obj, 4)
        _, count = unpack_from('<HH', obj, base)
        sequences = []
        for clip in unpack_from(f'<{count}H', obj, base + 4):
            if not clip:
                continue
            for direction in unpack_from('<32H', obj, base + clip):
                if not direction:
                    continue
                frame = base + clip + direction
                n, = unpack_from('<H', obj, frame + 6)
                sequences.append(unpack_from(f'<{n}H', obj, frame + 8))
        yield name, sequences


def sounds(bank):
    count, = unpack_from('<I', bank)
    position = 4
    for _ in range(count):
        size, _, _, units, length = unpack_from('<5I', bank, position + 12)
        position += 32
        decoded = zlib.decompress(bank[position:position + length])
        position += length
        name = decoded[:units*2].decode('utf-16-le').rstrip('\0').removesuffix(' (1)')
        data = decoded[units*2:]
        if len(decoded) != size or data[:4] != b'RIFF' or data[8:12] != b'WAVE':
            raise ValueError(f'Invalid sound {name}')
        yield name.lower().replace(' ', '_'), data
    if position != len(bank):
        raise ValueError('Invalid sound bank length')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    out = parser.parse_args().output
    out.mkdir(parents=True, exist_ok=True)
    banks = dict(chunks(Path('editor/GameOffEditor.dat').read_bytes()))
    clips = dict(animations(banks))
    clips['Tile_Floor_Stairs2'] = clips['Tile_Floor_Stairs Down']
    atlas = bytearray()
    frames = {}
    for i, w, h, dx, dy, rgba in images(banks[0x6666]):
        frames[i] = f'Frame {{ offset: {len(atlas)}, w: {w}, h: {h}, dx: {dx}, dy: {dy} }}'
        atlas.extend(rgba)
    tree = max(frames) + 1
    frames[tree] = f'Frame {{ offset: {len(atlas)}, w: 16, h: 16, dx: 8, dy: 8 }}'
    atlas.extend((out / 'tree.rgba').read_bytes())
    clips['Tile_Tree'] = [[tree]]
    if any(i not in frames for seqs in clips.values() for seq in seqs for i in seq):
        raise ValueError('Missing sprites')
    (out / 'atlas.bin').write_bytes(atlas)
    with (out / 'frames.rs').open('w') as dest:
        print('static FRAMES: &[Frame] = &[', file=dest)
        for i in range(max(frames)+1):
            print(frames.get(i, 'EMPTY') + ',', file=dest)
        print('];\npub fn tile(name: &str) -> u8 { match name {', file=dest)
        for name, seqs in clips.items():
            if name.startswith('Tile_'):
                print(f'{json.dumps(name)} => {seqs[0][0]},', file=dest)
        print('_ => 0, }}', file=dest)
    for name, data in sounds(banks[0x6668]):
        (out / f'{name}.wav').write_bytes(data)


if __name__ == '__main__':
    main()
