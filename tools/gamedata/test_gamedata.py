import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from gamedata import ParseError, extract, install_outputs, parse


class ParserTests(unittest.TestCase):
    def test_numeric_forms(self):
        self.assertEqual(parse('{ -7, 1.25, 1e3, -2.5E-2, 0x2a }'),
                         {1: -7, 2: 1.25, 3: 1000.0, 4: -0.025, 5: 42})

    def test_strings_and_long_brackets(self):
        value = parse('{ "line\\nquote\\"slash\\\\hex\\x41dec\\065", [[\nlong text\n]] }')
        self.assertEqual(value[1], 'line\nquote"slash\\hexAdecA')
        self.assertEqual(value[2], 'long text\n')

    def test_nested_tables_keys_separators_and_mixed_fields(self):
        value = parse('{ 5, [12] = { true; false, }, ["label"] = 8; name = { 2, child = 3, }, }')
        self.assertEqual(value, {1: 5, 12: {1: True, 2: False}, 'label': 8,
                                 'name': {1: 2, 'child': 3}})

    def test_comments_inside_and_after_values(self):
        value = parse('{ first = 1 -- line comment\n, second = --[[ block comment ]]\n'
                      '{ 2, -- trailing value comment\n 3 } -- end comment\n}')
        self.assertEqual(value, {'first': 1, 'second': {1: 2, 2: 3}})

    def test_unclosed_inputs_raise(self):
        for source in ('{ a = 1', '"unclosed', "'unclosed"):
            with self.subTest(source=source), self.assertRaises(ParseError):
                parse(source)

    def test_extract_records_assignment_and_skips_function_entry(self):
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / 'data.lua'
            path.write_text('pg.base.name.key = { value = 1 }\n'
                            'pg.base.name[22] = { value = require("x") }\n', encoding='utf-8')
            data, skipped = extract(path, r'pg\.base\.name\.([A-Za-z_][A-Za-z_0-9]*)\s*=')
            self.assertEqual(data, {'key': {'value': 1}})
            self.assertEqual(skipped, [])
            data, skipped = extract(path, r'pg\.base\.name\[(\d+)\]\s*=')
            self.assertEqual(data, {})
            self.assertEqual(len(skipped), 1)
            self.assertEqual(skipped[0][0], '22')
            self.assertIn('require', skipped[0][1])

    def test_json_output_order_is_deterministic(self):
        source = '{ z = 1, a = 2 }'
        outputs = [json.dumps(parse(source), sort_keys=True, separators=(',', ':')) for _ in range(2)]
        self.assertEqual(outputs[0], outputs[1])
        self.assertEqual(outputs[0], '{"a":2,"z":1}')

    def test_simple_constant_resolution_and_unresolved_identifier(self):
        with tempfile.TemporaryDirectory() as directory:
            path = pathlib.Path(directory) / 'data.lua'
            path.write_text('local ship_unlock = 7\nlocal label = "ok"\n'
                            'pg.base.name[1] = { limit = { ship_unlock, label } }\n'
                            'pg.base.name[2] = { limit = { unknown_value } }\n', encoding='utf-8')
            data, skipped = extract(path, r'pg\.base\.name\[(\d+)\]\s*=')
            self.assertEqual(data, {'1': {'limit': {1: 7, 2: 'ok'}}})
            self.assertEqual(skipped[0][0], '2')
            self.assertIn('unresolved identifier: unknown_value', skipped[0][1])

    def test_failed_staging_keeps_previous_output_tree(self):
        with tempfile.TemporaryDirectory() as directory:
            output = pathlib.Path(directory) / 'out'
            output.mkdir()
            existing = output / 'old.json'
            existing.write_text('old', encoding='utf-8')
            original_write_text = pathlib.Path.write_text

            def fail_new_file(path, *args, **kwargs):
                if path.name == 'new.json':
                    raise OSError('simulated write failure')
                return original_write_text(path, *args, **kwargs)

            with mock.patch.object(pathlib.Path, 'write_text', fail_new_file):
                with self.assertRaisesRegex(OSError, 'simulated'):
                    install_outputs(output, {'new.json': 'new'})
            self.assertEqual(existing.read_text(encoding='utf-8'), 'old')
            self.assertEqual(sorted(path.name for path in output.iterdir()), ['old.json'])

    def test_install_outputs_keeps_unrelated_files_and_replaces_known_ones(self):
        with tempfile.TemporaryDirectory() as directory:
            output = pathlib.Path(directory) / 'out'
            output.mkdir()
            (output / 'unrelated.txt').write_text('keep', encoding='utf-8')
            (output / 'table.json').write_text('old', encoding='utf-8')
            install_outputs(output, {'table.json': 'new', 'other.json': 'added'})
            self.assertEqual((output / 'unrelated.txt').read_text(encoding='utf-8'), 'keep')
            self.assertEqual((output / 'table.json').read_text(encoding='utf-8'), 'new')
            self.assertEqual((output / 'other.json').read_text(encoding='utf-8'), 'added')
            self.assertEqual(sorted(path.name for path in output.iterdir()),
                             ['other.json', 'table.json', 'unrelated.txt'])

    def test_install_outputs_restores_previous_files_when_replacement_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            output = pathlib.Path(directory) / 'out'
            output.mkdir()
            (output / 'unrelated.txt').write_text('keep', encoding='utf-8')
            (output / 'a.json').write_text('old-a', encoding='utf-8')
            (output / 'b.json').write_text('old-b', encoding='utf-8')
            original_replace = os.replace

            def fail_second_install(source, target):
                if pathlib.Path(source).name == 'b.json' and pathlib.Path(target) == output / 'b.json':
                    raise OSError('simulated replace failure')
                return original_replace(source, target)

            with mock.patch('os.replace', fail_second_install):
                with self.assertRaisesRegex(OSError, 'simulated'):
                    install_outputs(output, {'a.json': 'new-a', 'b.json': 'new-b'})
            self.assertEqual((output / 'a.json').read_text(encoding='utf-8'), 'old-a')
            self.assertEqual((output / 'b.json').read_text(encoding='utf-8'), 'old-b')
            self.assertEqual((output / 'unrelated.txt').read_text(encoding='utf-8'), 'keep')
            self.assertEqual(sorted(path.name for path in output.iterdir()),
                             ['a.json', 'b.json', 'unrelated.txt'])

    def test_skip_exit_allow_skipped_and_transactional_output(self):
        script = pathlib.Path(__file__).with_name('gamedata.py')
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            lua = root / 'lua'
            (lua / 'sharecfg').mkdir(parents=True)
            (lua / 'sharecfgdata').mkdir()
            (lua / 'sharecfg/ship_skin_template_sublist').mkdir()
            for relative in ('sharecfg/gameset.lua', 'sharecfgdata/ship_data_template.lua',
                             'sharecfgdata/ship_data_statistics.lua', 'sharecfgdata/ship_skin_template.lua',
                             'sharecfgdata/item_data_statistics.lua',
                             'sharecfg/ship_data_group.lua', 'sharecfg/skill_data_template.lua',
                             'sharecfg/ship_data_strengthen.lua', 'sharecfg/ship_transform.lua',
                             'sharecfg/transform_data_template.lua', 'sharecfg/intimacy_template.lua',
                             'sharecfg/ship_level.lua', 'sharecfg/spweapon_upgrade.lua',
                             'sharecfg/spweapon_type.lua', 'sharecfgdata/spweapon_data_statistics.lua'):
                (lua / relative).write_text('', encoding='utf-8')
            (lua / 'sharecfgdata/item_data_statistics.lua').write_text(
                '_G.pg.base.item_data_statistics[1] = { value = 1 }\n'
                '_G.pg.base.item_data_statistics[2] = { value = require("bad") }\n', encoding='utf-8')
            output = root / 'out'
            output.mkdir()
            (output / 'old.json').write_text('old', encoding='utf-8')
            command = [sys.executable, str(script), '--lua', str(lua), '--out', str(output)]
            result = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(result.returncode, 2)
            self.assertIn('item_data_statistics: key=2', result.stderr)
            self.assertTrue((output / 'old.json').exists())
            self.assertEqual(json.loads((output / 'item_data_statistics.json').read_text())['1']['value'], 1)
            (output / 'marker').write_text('unrelated', encoding='utf-8')
            result = subprocess.run(command + ['--allow-skipped'], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0)
            self.assertEqual((output / 'marker').read_text(encoding='utf-8'), 'unrelated')
            self.assertEqual((output / 'old.json').read_text(encoding='utf-8'), 'old')

    def test_new_tables_and_skin_sublist_are_extracted(self):
        script = pathlib.Path(__file__).with_name('gamedata.py')
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            lua = root / 'lua'
            (lua / 'sharecfg').mkdir(parents=True)
            (lua / 'sharecfgdata/ship_skin_template_sublist').mkdir(parents=True)
            (lua / 'sharecfg/ship_skin_template_sublist').mkdir()
            (lua / 'sharecfg/gameset.lua').write_text('pg.base.gameset.test = { key_value = 1 }', encoding='utf-8')
            (lua / 'sharecfgdata').mkdir(exist_ok=True)
            for name in ('ship_data_template', 'ship_data_statistics', 'ship_skin_template', 'item_data_statistics', 'spweapon_data_statistics'):
                (lua / f'sharecfgdata/{name}.lua').write_text('', encoding='utf-8')
            rows = {
                'ship_data_group': '{ group_type = 11, handbook_type = 1 }',
                'skill_data_template': '{ id = 12, max_level = 10 }',
                'ship_data_strengthen': '{ id = 13, durability = { 1, 2 } }',
                'ship_data_trans': '{ group_id = 1, transform_list = { { { 3, 501 } } } }',
                'ship_data_blueprint': '{ strengthen_effect = { 101 }, fate_strengthen = { 102 } }',
                'ship_strengthen_blueprint': '{ lv = 30 }',
                'ship_transform': '{ id = 14, ship_id = 15 }',
                'transform_data_template': '{ id = 16, level = 2 }',
                'intimacy_template': '{ id = 1, upper_bound = 20000 }',
                'ship_level': '{ level = 125, exp = 0 }',
                'ship_data_breakout': '{ breakout_id = 1001, level = 10, use_char_num = 1, use_gold = 100, use_item = { { 1, 2 } } }',
                'equip_skin_template': '{ equip_type = { 10, 11 } }',
                'spweapon_upgrade': '{ upgrade_use_pt = 10, reset_use_item = { { 1, 2 } } }',
                'spweapon_type': '{ ship_type = { 1, 2 } }',
                'dorm3d_ins_chat_language': '{ option = { { 7, 8 } } }',
                'dorm3d_ins_player_template': '{ message = { "yes", "no" } }',
            }
            for name, row in rows.items():
                (lua / f'sharecfg/{name}.lua').write_text(f'pg.base.{name}[1] = {row}\n', encoding='utf-8')
            (lua / 'sharecfg/island_set.lua').write_text(
                'pg.base.island_set.initial_scene = { key_value = 100 }\n', encoding='utf-8')
            (lua / 'sharecfg/island_shop_goods.lua').write_text(
                'pg.base.island_shop_goods[123] = { limited_num = 3 }\n', encoding='utf-8')
            (lua / 'sharecfg/ship_meta_breakout.lua').write_text('pg.ship_meta_breakout.all = { 10, 11 }', encoding='utf-8')
            (lua / 'sharecfgdata/ship_skin_template.lua').write_text(
                '_G.pg.base.ship_skin_template[20] = { id = 20, ship_group = 2, name = "base" }\n', encoding='utf-8')
            (lua / 'sharecfg/ship_skin_template_sublist/skin.lua').write_text(
                'pg.base.ship_skin_template[21] = { id = 21, ship_group = 2, name = "sub" }\n', encoding='utf-8')
            output = root / 'out'
            result = subprocess.run([sys.executable, str(script), '--lua', str(lua), '--out', str(output)],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            for name in rows:
                self.assertEqual(len(json.loads((output / f'{name}.json').read_text())), 1)
            self.assertEqual(json.loads((output / 'island_set.json').read_text())['initial_scene']['key_value'], 100)
            self.assertEqual(json.loads((output / 'island_shop_goods.json').read_text())['123']['limited_num'], 3)
            self.assertEqual(json.loads((output / 'ship_meta_breakout.json').read_text()), {'1': 10, '2': 11})
            skin_rows = json.loads((output / 'ship_skin_template.json').read_text())
            self.assertEqual(sorted(skin_rows), ['20', '21'])
            self.assertEqual(len(json.loads((output / 'spweapon_upgrade.json').read_text())), 1)
            template = '{ id = 1, all_fields = { 2, 3 }, group_type = 4 }'
            for name in ('ship_data_template', 'ship_data_statistics'):
                path = lua / f'sharecfgdata/{name}.lua'
                path.write_text(f'_G.pg.base.{name}[1] = {template}\n', encoding='utf-8')
            subprocess.run([sys.executable, str(script), '--lua', str(lua), '--out', str(output)], check=True,
                           capture_output=True, text=True)
            self.assertEqual(json.loads((output / 'ship_data_template.json').read_text())['1']['all_fields'],
                             {'1': 2, '2': 3})


if __name__ == '__main__':
    unittest.main()
