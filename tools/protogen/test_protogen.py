import unittest
import pathlib
import subprocess
import sys
import tempfile

from protogen import parse, parse_manifest, parse_manifest_entries


class ParseManifestTests(unittest.TestCase):
    def test_p18_rank_info_is_distinct(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            protocol = root / 'net/protocol'
            protocol.mkdir(parents=True)
            (protocol / 'p18_pb.lua').write_text(
                'RANK_INFO = slot0.Descriptor()\nRANK_INFO.name = "rank_info"\n'
                'SC_18202 = slot0.Descriptor()\nSC_18202.name = "sc_18202"\n'
                'slot2.SC_18202_FIELD_LIST.SC_18202_LIST_FIELD = slot0.FieldDescriptor()\n'
                'slot2.SC_18202_FIELD_LIST.SC_18202_LIST_FIELD.message_type = RANK_INFO\n',
                encoding='utf-8',
            )
            (protocol / 'p62_pb.lua').write_text(
                'RANK_INFO = slot0.Descriptor()\nRANK_INFO.name = "rank_info"\n',
                encoding='utf-8',
            )
            (protocol / 'p61_pb.lua').write_text(
                'RANK_INFO = slot0.Descriptor()\nRANK_INFO.name = "rank_info"\n'
                'SC_61030 = slot0.Descriptor()\nSC_61030.name = "sc_61030"\n'
                'slot2.SC_61030_FIELD_LIST.SC_61030_LIST_FIELD = slot0.FieldDescriptor()\n'
                'slot2.SC_61030_FIELD_LIST.SC_61030_LIST_FIELD.message_type = RANK_INFO\n',
                encoding='utf-8',
            )
            messages = parse(root)
            self.assertEqual(messages['RANK_INFO_P61']['file'], 'p61_pb.lua')
            self.assertEqual(messages['SC_61030']['fields'][0]['message_type'], 'RANK_INFO_P61')
            self.assertEqual(messages['RANK_INFO_P18']['file'], 'p18_pb.lua')
            self.assertEqual(messages['RANK_INFO']['file'], 'p62_pb.lua')
            self.assertEqual(messages['SC_18202']['fields'][0]['message_type'], 'RANK_INFO_P18')

    def test_rpc_entries(self):
        self.assertEqual(parse_manifest('rpc 12034 12035'), ['CS_12034', 'SC_12035'])

    def test_push_entries(self):
        self.assertEqual(parse_manifest('push SC_11000\npush SC_11003'), ['SC_11000', 'SC_11003'])

    def test_oneway_entries(self):
        self.assertEqual(parse_manifest('oneway 25036'), ['CS_25036'])
        self.assertEqual(parse_manifest_entries('oneway 25036'), [(25036, 'CS_25036')])

    def test_blank_lines(self):
        self.assertEqual(parse_manifest('\n  \nrpc 12034 12035\n\npush SC_11000\n'), ['CS_12034', 'SC_12035', 'SC_11000'])

    def test_invalid_entry_reports_line_number(self):
        with self.assertRaisesRegex(ValueError, r'line 3:'):
            parse_manifest('\nrpc 12034 12035\nSC_11000 SC_11003')

    def test_missing_id_reports_line_number(self):
        with self.assertRaisesRegex(ValueError, r'line 1:'):
            parse_manifest('rpc 12034')

    def test_registry_entries(self):
        self.assertEqual(parse_manifest_entries('rpc 12034 12035\npush SC_11000'), [(12034, 'CS_12034'), (12035, 'SC_12035'), (11000, 'SC_11000')])

    def test_registry_generation_is_stable(self):
        script = pathlib.Path(__file__).with_name('protogen.py')
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            lua = root / 'lua'
            (lua / 'net/protocol').mkdir(parents=True)
            (lua / 'net/protocol/test_pb.lua').write_text(
                'CS_12034 = slot0.Descriptor()\nslot0.CS_12034.name = "p12.CS_12034"\n'
                'CS_12034_FIELD_LIST = slot0.Descriptor()\n'
                'slot0.CS_12034_FIELD_LIST.ship_id = slot0.FieldDescriptor()\n'
                'slot0.CS_12034_FIELD_LIST.ship_id.name = "ship_id"\n'
                'slot0.CS_12034_FIELD_LIST.ship_id.number = 1\n'
                'slot0.CS_12034_FIELD_LIST.ship_id.label = 2\n'
                'slot0.CS_12034_FIELD_LIST.ship_id.type = 13\n'
                'SC_12035 = slot0.Descriptor()\nslot0.SC_12035.name = "p12.SC_12035"\n',
                encoding='utf-8',
            )
            manifest = root / 'manifest.txt'
            manifest.write_text('rpc 12034 12035\n', encoding='utf-8')
            output = root / 'out'
            output.mkdir()
            unrelated = output / 'keep.txt'
            unrelated.write_text('keep', encoding='utf-8')
            command = [sys.executable, str(script), '--lua', str(lua), '--manifest', str(manifest), '--out', str(output)]
            subprocess.run(command, check=True)
            self.assertEqual(unrelated.read_text(encoding='utf-8'), 'keep')
            first = (output / 'mod.rs').read_bytes()
            subprocess.run(command, check=True)
            second = (output / 'mod.rs').read_bytes()
            self.assertEqual(first, second)
            self.assertIn(b'pub fn describe(packet_id: u16)', first)
            self.assertIn(b'12034 => Some(Descriptor', first)
            self.assertIn(b'impl crate::packet::Required for Cs12034', first)
            self.assertIn(b"const REQUIRED: &'static [u32] = &[1]", first)
            self.assertIn(b"const REQUIRED: &'static [u32] = &[]", first)

    def test_invalid_manifest_preserves_existing_output(self):
        script = pathlib.Path(__file__).with_name('protogen.py')
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            lua = root / 'lua'
            (lua / 'net/protocol').mkdir(parents=True)
            manifest = root / 'manifest.txt'
            manifest.write_text('invalid\n', encoding='utf-8')
            output = root / 'out'
            output.mkdir()
            generated = output / 'mod.rs'
            generated.write_text('old', encoding='utf-8')
            result = subprocess.run([sys.executable, str(script), '--lua', str(lua), '--manifest', str(manifest), '--out', str(output)], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(generated.read_text(encoding='utf-8'), 'old')


if __name__ == '__main__':
    unittest.main()
