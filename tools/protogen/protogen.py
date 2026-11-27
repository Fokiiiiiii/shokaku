import argparse
import pathlib
import re
import subprocess
import sys
import tempfile

TYPES = {1: 'double', 2: 'float', 3: 'int64', 4: 'uint64', 5: 'int32', 6: 'fixed64', 7: 'fixed32', 8: 'bool', 9: 'string', 12: 'bytes', 13: 'uint32', 15: 'sfixed32', 16: 'sfixed64', 17: 'sint32', 18: 'sint64'}

def snake(value):
    value = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', value)
    value = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', value)
    return re.sub(r'[^a-zA-Z0-9]+', '_', value).strip('_').lower()

def pascal(value):
    if value == 'PB_VECTOR_3': return 'PbVectorUnderscore3'
    return ''.join(part[:1].upper() + part[1:].lower() for part in re.split(r'[^A-Za-z0-9]+', value) if part)

def parse_manifest(text):
    roots = []
    for line_number, line in enumerate(text.splitlines(), 1):
        parts = line.split()
        if not parts:
            continue
        if parts[0] == 'rpc' and len(parts) == 3 and all(re.fullmatch(r'[0-9]+', value) for value in parts[1:]):
            roots.extend((f'CS_{parts[1]}', f'SC_{parts[2]}'))
        elif parts[0] == 'push' and len(parts) == 2 and re.fullmatch(r'[A-Za-z][A-Za-z0-9_]*', parts[1]):
            roots.append(parts[1])
        elif parts[0] == 'oneway' and len(parts) == 2 and re.fullmatch(r'[0-9]+', parts[1]):
            roots.append(f'CS_{parts[1]}')
        else:
            raise ValueError(f'invalid manifest line {line_number}: {line}')
    return roots

def parse_manifest_entries(text):
    entries = []
    for line_number, line in enumerate(text.splitlines(), 1):
        parts = line.split()
        if not parts:
            continue
        if parts[0] == 'rpc' and len(parts) == 3 and all(re.fullmatch(r'[0-9]+', value) for value in parts[1:]):
            entries.extend(((int(parts[1]), f'CS_{parts[1]}'), (int(parts[2]), f'SC_{parts[2]}')))
        elif parts[0] == 'push' and len(parts) == 2 and re.fullmatch(r'[A-Za-z][A-Za-z0-9_]*', parts[1]):
            match = re.search(r'([0-9]+)$', parts[1])
            if not match: raise ValueError(f'invalid manifest line {line_number}: {line}')
            entries.append((int(match.group(1)), parts[1]))
        elif parts[0] == 'oneway' and len(parts) == 2 and re.fullmatch(r'[0-9]+', parts[1]):
            entries.append((int(parts[1]), f'CS_{parts[1]}'))
        else:
            raise ValueError(f'invalid manifest line {line_number}: {line}')
    return entries

def parse(lua_root):
    messages = {}
    files = sorted((lua_root / 'net/protocol').glob('*_pb.lua'))
    for path in files:
        text = path.read_text(encoding='utf-8')
        descriptors = {m.group(1): {} for m in re.finditer(r'(?m)^([A-Za-z][A-Za-z0-9_]*) = slot0\.Descriptor\(\)', text)}
        for name, props in descriptors.items():
            nm = re.search(rf'(?m)^{re.escape(name)}\.name = "([^"]+)"', text)
            props['wire_name'] = nm.group(1) if nm else name.lower()
            props['fields'] = []
        fields = {}
        for m in re.finditer(r'slot\d+\.([A-Za-z0-9_]+)_FIELD_LIST\.([A-Za-z0-9_]+) = slot0\.FieldDescriptor\(\)', text):
            fields[m.group(2)] = {'owner':m.group(1)}
        for key, props in fields.items():
            for prop, val in re.findall(rf'(?m)^slot\d+\.{re.escape(props["owner"])}_FIELD_LIST\.{re.escape(key)}\.(name|number|label|type|type_name|message_type|enum_type|default_value) = (.+)$', text):
                val = val.strip()
                if val.startswith('"') and val.endswith('"'): val = val[1:-1]
                elif val.startswith('{'): val = None
                props[prop] = val
            base = props['owner']
            if base in descriptors:
                descriptors[base]['fields'].append(props)
        if path.name == 'p12_pb.lua' and 'GROUPINFO' in descriptors:
            descriptors['FLEET_GROUPINFO'] = descriptors.pop('GROUPINFO')
            for props in descriptors.values():
                for field in props['fields']:
                    if field.get('message_type') == 'GROUPINFO':
                        field['message_type'] = 'FLEET_GROUPINFO'
        if path.name in ('p18_pb.lua', 'p61_pb.lua') and 'RANK_INFO' in descriptors:
            rank_name = 'RANK_INFO_' + path.stem.split('_')[0].upper()
            descriptors[rank_name] = descriptors.pop('RANK_INFO')
            for props in descriptors.values():
                for field in props['fields']:
                    if field.get('message_type') == 'RANK_INFO':
                        field['message_type'] = rank_name
        descriptor_by_wire = {props['wire_name'].split('.')[-1]: name for name, props in descriptors.items()}
        direct_fields = {}
        for slot, prop, value in re.findall(
            r'(?m)^slot(\d+)\.(name|full_name|number|label|type|message_type) = (.+)$', text
        ):
            value = value.strip()
            if value.startswith('"') and value.endswith('"'):
                value = value[1:-1]
            direct_fields.setdefault(slot, {})[prop] = value
        for props in direct_fields.values():
            fullname = props.get('full_name', '').split('.')
            if len(fullname) < 3 or fullname[-2] not in descriptor_by_wire:
                continue
            base = descriptor_by_wire[fullname[-2]]
            field = dict(props)
            field['owner'] = base
            descriptors[base]['fields'].append(field)
        for name, props in descriptors.items():
            props['file'] = path.name
            messages[name] = props
    return messages

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--lua', required=True, type=pathlib.Path)
    ap.add_argument('--manifest', type=pathlib.Path, default=pathlib.Path(__file__).with_name('manifest.txt'))
    ap.add_argument('--out', type=pathlib.Path, default=pathlib.Path(__file__).parents[2] / 'crates/shokaku-core/src/proto')
    args = ap.parse_args()
    all_msgs = parse(args.lua)
    names_by_wire = {m['wire_name'].split('.')[-1]: n for n,m in all_msgs.items()}
    selected = set()
    try:
        roots = parse_manifest(args.manifest.read_text(encoding='utf-8'))
    except ValueError as error:
        raise SystemExit(str(error)) from None
    queue = []
    for name in roots:
        if name not in all_msgs: raise SystemExit(f'message missing from Lua: {name}')
        queue.append(name)
    while queue:
        name = queue.pop()
        if name in selected: continue
        selected.add(name)
        for field in all_msgs[name]['fields']:
            t = int(field.get('type', '0'))
            if t == 11:
                ref = names_by_wire.get((field.get('type_name') or '').split('.')[-1]) or (field.get('message_type') or '').split('.')[-1]
                if not ref: raise SystemExit(f'unresolved message reference in {name}: {field}')
                queue.append(ref)
    used = sorted(selected)
    out_lines = []
    rust_types = {1:'f64',2:'f32',3:'i64',4:'u64',5:'i32',6:'u64',7:'u32',8:'bool',9:'String',12:'Vec<u8>',13:'u32',15:'i32',16:'i64',17:'i32',18:'i64'}
    for name in used:
        fields = sorted(all_msgs[name]['fields'], key=lambda f:int(f['number']))
        out_lines += ['#[derive(Clone, PartialEq, prost::Message)]', f'pub struct {pascal(name)} {{']
        for f in fields:
            label = {'1':'optional','2':'required','3':'repeated'}.get(f.get('label'))
            if not label: raise SystemExit(f'invalid label for {name}.{f.get("name")}')
            number = int(f['number']); typ = int(f.get('type','0'))
            if typ == 11:
                ref = names_by_wire.get((f.get('type_name') or '').split('.')[-1]) or (f.get('message_type') or '').split('.')[-1]
                pt = 'message'; basetype = pascal(ref)
            elif typ == 14:
                pt = 'int32'; basetype = 'i32'
            elif typ in (10,):
                ref = names_by_wire.get((f.get('type_name') or '').split('.')[-1]) or (f.get('message_type') or '').split('.')[-1]
                pt = 'message'; basetype = pascal(ref)
            else:
                pt = {1:'double',2:'float',3:'int64',4:'uint64',5:'int32',6:'fixed64',7:'fixed32',8:'bool',9:'string',12:'bytes',13:'uint32',15:'sfixed32',16:'sfixed64',17:'sint32',18:'sint64'}.get(typ)
                if pt is None: raise SystemExit(f'unsupported type {typ} in {name}.{f.get("name")}')
                basetype = rust_types[typ]
            if label == 'repeated': ty = f'Vec<{basetype}>'
            elif label == 'optional': ty = f'Option<{basetype}>'
            else: ty = basetype
            attr = f'#[prost({pt}, {label}, tag = "{number}"' + (', packed = "false"' if label == 'repeated' and pt not in ('message', 'bytes') else '') + ')]'
            out_lines += [f'    {attr}', f'    pub {"r#" if snake(f["name"]) in {"type", "box"} else ""}{snake(f["name"])}: {ty},']
        out_lines += ['}', '']
        required = [int(f['number']) for f in fields if f.get('label') == '2']
        out_lines += [f"impl crate::packet::Required for {pascal(name)} {{", f"    const REQUIRED: &'static [u32] = &{required!r};", '}', '']
    entries = parse_manifest_entries(args.manifest.read_text(encoding='utf-8'))
    out_lines += ['pub struct Descriptor {', "    pub name: &'static str,", '    pub decode: fn(&[u8]) -> Option<String>,', '}', '', 'pub fn describe(packet_id: u16) -> Option<Descriptor> {', '    match packet_id {']
    for packet_id, name in entries:
        out_lines += [f'        {packet_id % 65536} => Some(Descriptor {{ name: "{name}", decode: |bytes| {{', f'            let message = <{pascal(name)} as prost::Message>::decode(bytes).ok()?;', '            Some(format!("{message:?}"))', '        } }),']
    out_lines += ['        _ => None,', '    }', '}']
    args.out.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix='.mod.rs.', suffix='.tmp', dir=args.out)
    output = pathlib.Path(temporary)
    try:
        with open(fd, 'w', encoding='utf-8') as stream:
            stream.write('\n'.join(out_lines))
        subprocess.run(['rustfmt', str(output)], check=True)
        output.replace(args.out / 'mod.rs')
    finally:
        output.unlink(missing_ok=True)

if __name__ == '__main__': main()
