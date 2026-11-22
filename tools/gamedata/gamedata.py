import argparse
import json
import pathlib
import re
import sys

TOKEN = re.compile(r'\s+|--\[(=*)\[.*?\]\1\]|--[^\n]*|\[(=*)\[.*?\]\2\]|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|0[xX][0-9a-fA-F]+|-?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?|[A-Za-z_][A-Za-z_0-9]*|[{}\[\]=,;.]', re.S)

class ParseError(ValueError):
    pass

class Parser:
    def __init__(self, text):
        self.tokens = []
        pos = 0
        while pos < len(text):
            match = TOKEN.match(text, pos)
            if not match:
                raise ParseError('unexpected character: ' + repr(text[pos]))
            token = match.group()
            pos = match.end()
            if token.isspace() or token.startswith('--'):
                continue
            self.tokens.append(token)
        self.i = 0

    def peek(self):
        return self.tokens[self.i] if self.i < len(self.tokens) else None

    def take(self):
        token = self.peek()
        if token is None:
            raise ParseError('unexpected end')
        self.i += 1
        return token

    def string(self, token):
        if token[0] == '[':
            equals = re.match(r'\[(=*)\[', token).group(1)
            return token[len(equals) + 2:-len(equals) - 2].lstrip('\n')
        body = token[1:-1]
        def replace(match):
            escape = match.group(1)
            if escape in {'n', 'r', 't', '\\', "'", '"'}:
                return {'n': '\n', 'r': '\r', 't': '\t', '\\': '\\', "'": "'", '"': '"'}[escape]
            if escape.startswith('x'):
                return chr(int(escape[1:], 16))
            if escape.isdigit():
                return chr(int(escape))
            if escape == '\n': return ''
            raise ParseError('unsupported escape: \\' + escape)
        return re.sub(r'\\(x[0-9a-fA-F]{2}|\d{1,3}|.|\n)', replace, body)

    def value(self):
        t = self.take()
        if t == '{':
            result = {}
            array_index = 1
            while self.peek() != '}':
                if self.peek() is None:
                    raise ParseError('unclosed table')
                if self.peek() == '[':
                    self.take(); key = self.value()
                    if self.take() != ']': raise ParseError('expected ]')
                    if self.take() != '=': raise ParseError('expected =')
                elif self.i + 1 < len(self.tokens) and re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*', self.peek()) and self.tokens[self.i + 1] == '=':
                    key = self.take(); self.take()
                else:
                    key = array_index; array_index += 1
                result[key] = self.value()
                if self.peek() in (',', ';'): self.take()
                elif self.peek() != '}': raise ParseError('expected separator')
            self.take()
            return result
        if t in ('true', 'false'): return t == 'true'
        if t == 'nil': return None
        if t.startswith(('"', "'", '[')): return self.string(t)
        if re.fullmatch(r'0[xX][0-9a-fA-F]+', t): return int(t, 16)
        if re.fullmatch(r'-?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?', t):
            return float(t) if any(c in t for c in '.eE') else int(t)
        raise ParseError('unsupported value: ' + t)

def parse(text):
    parser = Parser(text)
    value = parser.value()
    if parser.peek() is not None: raise ParseError('trailing input')
    return value

def extract(path, pattern):
    text = path.read_text(encoding='utf-8')
    found = {}
    skipped = []
    for match in re.finditer(pattern, text):
        key = match.group(1)
        start = match.end()
        while start < len(text) and text[start].isspace(): start += 1
        if start >= len(text) or text[start] != '{': continue
        depth = 0; quote = None; escape = False; end = start
        for end in range(start, len(text)):
            c = text[end]
            if quote:
                if escape: escape = False
                elif c == '\\': escape = True
                elif c == quote: quote = None
            elif c in ('"', "'"): quote = c
            elif c == '{': depth += 1
            elif c == '}':
                depth -= 1
                if depth == 0: break
        raw = text[start:end + 1]
        if re.search(r'\b(function|require)\s*\(?', raw):
            skipped.append((key, 'contains function or require call')); continue
        try: found[key] = parse(raw)
        except ParseError as error:
            skipped.append((key, str(error)))
    return found, skipped

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--lua', required=True, type=pathlib.Path)
    ap.add_argument('--out', required=True, type=pathlib.Path)
    args = ap.parse_args()
    root = args.lua
    jobs = {
        'gameset': [(root/'sharecfg/gameset.lua', r'pg\.base\.gameset\.([A-Za-z_][A-Za-z_0-9]*)\s*=')],
        'ship_data_template': [(root/'sharecfgdata/ship_data_template.lua', r'(?:_G\.)?pg\.base\.ship_data_template\[(\d+)\]\s*=')],
        'ship_data_statistics': [(root/'sharecfgdata/ship_data_statistics.lua', r'(?:_G\.)?pg\.base\.ship_data_statistics\[(\d+)\]\s*=')],
        'ship_skin_template': [(root/'sharecfgdata/ship_skin_template.lua', r'(?:_G\.)?pg\.base\.ship_skin_template\[(\d+)\]\s*=')] + [(p, r'\[(\d+)\]\s*=') for p in sorted((root/'sharecfg/ship_skin_template_sublist').glob('*.lua'))],
        'item_data_statistics': [(root/'sharecfgdata/item_data_statistics.lua', r'(?:_G\.)?pg\.base\.item_data_statistics\[(\d+)\]\s*=')],
    }
    args.out.mkdir(parents=True, exist_ok=True)
    for name, files in jobs.items():
        records = {}; skipped = []
        for path, pattern in files:
            data, ignored = extract(path, pattern); records.update(data); skipped.extend(ignored)
        ordered = {k: records[k] for k in sorted(records, key=lambda x: (not x.isdigit(), int(x) if x.isdigit() else x))}
        (args.out/(name+'.json')).write_text(json.dumps(ordered, ensure_ascii=False, sort_keys=True, separators=(',', ':'))+'\n', encoding='utf-8')
        for key, reason in sorted(skipped, key=lambda item: (item[0], item[1])):
            print(f'{name}: key={key} reason={reason}', file=sys.stderr)
        print(f'{name}: rows={len(ordered)} skipped={len(skipped)}')

if __name__ == '__main__': main()
