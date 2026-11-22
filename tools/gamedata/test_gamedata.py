import json
import pathlib
import tempfile
import unittest

from gamedata import ParseError, extract, parse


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


if __name__ == '__main__':
    unittest.main()
