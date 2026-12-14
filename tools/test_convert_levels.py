"""Regression checks against placements in the original Clickteam level files."""

import tempfile
import unittest
from pathlib import Path

from convert_levels import ROOT, parse_arr


class LevelConversionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.levels = {p.stem: parse_arr(p) for p in (ROOT / 'levels').glob('*.arr')}

    def test_static_records_keep_their_final_tile(self):
        layers = self.levels['Big run']['layers']
        for layer, count, tile, x, y in [
            ('floors', 720, 'Tile_Floor_Stairs2', 2192, 816),
            ('items', 24, 'Tile_Item_Key', 2496, 1088),
            ('walls', 392, 'Tile_Door Elevator', 2368, 1024),
            ('furniture', 141, 'Tile_Sofa Straight', 2384, 1104),
        ]:
            with self.subTest(layer=layer):
                self.assertEqual(len(layers[layer]), count)
                self.assertEqual(layers[layer][-1], {'type': tile, 'x': x, 'y': y})

    def test_original_player_starts_and_enemy_counts(self):
        expected = {
            'Tutorial Level': (1920, 2000, 18),
            'alley': (1776, 3824, 65),
            'diner': (1968, 2144, 41),
            'hotel': (2096, 2016, 6),
            'maze2': (1536, 1712, 53),
            'Big run': (2144, 1376, 0),
        }
        for name, (x, y, enemy_count) in expected.items():
            with self.subTest(level=name):
                layers = self.levels[name]['layers']
                self.assertEqual(layers['player'], [{'type': 'Tile_Player_Start', 'x': x, 'y': y}])
                self.assertEqual(len(layers['enemies']), enemy_count)

    def test_big_run_stairs_have_both_endpoints(self):
        pads = self.levels['Big run']['layers']['teleporters']
        self.assertCountEqual([(p['text'], p['x'], p['y']) for p in pads], [
            ('left stair', 2208, 992), ('left stair', 2192, 816),
            ('right stair', 2368, 1008), ('right stair', 2672, 1088),
        ])

    def test_tutorial_keeps_messages_and_last_timer_record(self):
        layers = self.levels['Tutorial Level']['layers']
        self.assertEqual(len(layers['messages']), 17)
        self.assertIn({
            'type': 'Tile_Message', 'x': 3008, 'y': 1712,
            'text': "Congratulations, you've completed the tutorial",
        }, layers['messages'])
        self.assertIn({'type': 'Tile_Timer', 'x': 2032, 'y': 2144, 'text': '400'},
                      layers['furniture'])

    def test_truncated_array_rejected(self):
        source = (ROOT / 'levels' / 'Big run.arr').read_bytes()
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / 'truncated.arr'
            path.write_bytes(source[:-1])
            with self.assertRaisesRegex(ValueError, 'truncated'):
                parse_arr(path)


if __name__ == '__main__':
    unittest.main()
