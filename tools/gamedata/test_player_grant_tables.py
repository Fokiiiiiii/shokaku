import pathlib
import unittest

from gamedata import extract


class PlayerGrantTablesTests(unittest.TestCase):
    def test_real_player_tables(self):
        root = pathlib.Path('/ref/lua/repo/JP/sharecfg')
        if not root.exists():
            self.skipTest('Lua reference is unavailable')
        for name, count in (('user_level', 200), ('player_resource', 716)):
            with self.subTest(name=name):
                rows, skipped = extract(root / f'{name}.lua', rf'(?:_G\.)?pg\.base\.{name}\[(\d+)\]\s*=')
                self.assertEqual(skipped, [])
                self.assertEqual(len(rows), count)
        levels, _ = extract(root / 'user_level.lua', r'pg\.base\.user_level\[(\d+)\]\s*=')
        self.assertEqual(levels['150']['max_gold'], 95400)
        self.assertEqual(levels['150']['max_oil'], 15900)


if __name__ == '__main__':
    unittest.main()
