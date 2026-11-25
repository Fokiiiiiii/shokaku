import json
import pathlib
import subprocess
import sys
import tempfile
import unittest


class SocialTablesTest(unittest.TestCase):
    def test_social_tables_are_exported(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            share = root / 'sharecfg'
            data = root / 'sharecfgdata'
            share.mkdir()
            data.mkdir()
            (share / 'ship_skin_template_sublist').mkdir()
            for name in ('gameset', 'ship_data_group', 'skill_data_template',
                         'ship_data_strengthen', 'ship_transform', 'transform_data_template',
                         'intimacy_template', 'ship_level'):
                (share / f'{name}.lua').write_text('', encoding='utf-8')
            for name in ('ship_data_template', 'ship_data_statistics', 'ship_skin_template',
                         'item_data_statistics'):
                (data / f'{name}.lua').write_text('', encoding='utf-8')
            for name in ('activity_ins_template', 'activity_ins_npc_template', 'activity_ins_chat_group'):
                (share / f'{name}.lua').write_text(
                    f'pg.base.{name}[17] = {{ id = 17, values = {{ 1, 2 }} }}', encoding='utf-8')
            (share / 'activity_ins_language.lua').write_text(
                'pg.base.activity_ins_language.ins_op_17_1_1 = { value = "choice" }', encoding='utf-8')
            output = root / 'out'
            script = pathlib.Path(__file__).with_name('gamedata.py')
            subprocess.run([sys.executable, str(script), '--lua', str(root), '--out', str(output)],
                           check=True, capture_output=True, text=True)
            for name in ('activity_ins_template', 'activity_ins_npc_template', 'activity_ins_chat_group'):
                rows = json.loads((output / f'{name}.json').read_text())
                self.assertEqual(rows['17']['values'], {'1': 1, '2': 2})
            language = json.loads((output / 'activity_ins_language.json').read_text())
            self.assertEqual(language['ins_op_17_1_1']['value'], 'choice')


if __name__ == '__main__':
    unittest.main()
