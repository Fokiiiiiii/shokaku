import argparse
import json
import os
import pathlib
import re
import shutil
import sys
import tempfile

TOKEN = re.compile(r'\s+|--\[(=*)\[.*?\]\1\]|--[^\n]*|\[(=*)\[.*?\]\2\]|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|0[xX][0-9a-fA-F]+|-?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?|[A-Za-z_][A-Za-z_0-9]*|[{}\[\]=,;.]', re.S)

class ParseError(ValueError):
    pass

class Parser:
    def __init__(self, text, constants=None):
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
        self.constants = constants or {}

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
        if re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*', t):
            if t in self.constants:
                return self.constants[t]
            raise ParseError('unresolved identifier: ' + t)
        raise ParseError('unsupported value: ' + t)

def parse(text, constants=None):
    parser = Parser(text, constants)
    value = parser.value()
    if parser.peek() is not None: raise ParseError('trailing input')
    return value

def simple_constants(text):
    definitions = {}
    literal = r'(?:"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])*\'|-?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][+-]?\d+)?|true|false)'
    for match in re.finditer(rf'(?m)^\s*(?:local\s+)?([A-Za-z_][A-Za-z_0-9]*)\s*=\s*({literal})\s*(?:[,;]|$)', text):
        try:
            definitions[match.group(1)] = parse(match.group(2), definitions)
        except ParseError:
            continue
    return definitions

def extract(path, pattern):
    text = path.read_text(encoding='utf-8')
    found = {}
    skipped = []
    constants = simple_constants(text)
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
        try: found[key] = parse(raw, constants)
        except ParseError as error:
            skipped.append((key, str(error)))
    return found, skipped

def install_outputs(out, outputs):
    out.mkdir(parents=True, exist_ok=True)
    stage = pathlib.Path(tempfile.mkdtemp(prefix='.stage-', dir=out))
    backups = {}
    installed = []
    try:
        for filename, contents in outputs.items():
            (stage/filename).write_text(contents, encoding='utf-8')
        for filename in outputs:
            target = out/filename
            if target.exists():
                backup = stage/f'backup-{filename}'
                os.replace(target, backup)
                backups[filename] = backup
        try:
            for filename in outputs:
                os.replace(stage/filename, out/filename)
                installed.append(filename)
        except Exception:
            for filename in installed:
                (out/filename).unlink(missing_ok=True)
            for filename, backup in backups.items():
                os.replace(backup, out/filename)
            raise
    finally:
        shutil.rmtree(stage, ignore_errors=True)

def stringify_keys(value):
    if isinstance(value, dict):
        return {str(k): stringify_keys(v) for k, v in value.items()}
    if isinstance(value, list):
        return [stringify_keys(v) for v in value]
    return value


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--lua', required=True, type=pathlib.Path)
    ap.add_argument('--out', required=True, type=pathlib.Path)
    ap.add_argument('--allow-skipped', action='store_true')
    args = ap.parse_args()
    root = args.lua
    jobs = {
        'lover_reward': [(root/'sharecfg/lover_reward.lua', r'(?:_G\.)?pg\.base\.lover_reward\[(\d+)\]\s*=')],
        'lover_letter_content': [(root/'sharecfg/lover_letter_content.lua', r'(?:_G\.)?pg\.base\.lover_letter_content\[(\d+)\]\s*=')],
        'lover_character_template': [(root/'sharecfg/lover_character_template.lua', r'(?:_G\.)?pg\.base\.lover_character_template\[(\d+)\]\s*=')],
        'collection_template': [(root/'sharecfg/collection_template.lua', r'(?:_G\.)?pg\.base\.collection_template\[(\d+)\]\s*=')],
        'activity_ins_template': [(root/'sharecfg/activity_ins_template.lua', r'(?:_G\.)?pg\.base\.activity_ins_template\[(\d+)\]\s*=')],
        'activity_ins_npc_template': [(root/'sharecfg/activity_ins_npc_template.lua', r'(?:_G\.)?pg\.base\.activity_ins_npc_template\[(\d+)\]\s*=')],
        'activity_ins_language': [(root/'sharecfg/activity_ins_language.lua', r'pg\.base\.activity_ins_language\.([A-Za-z_][A-Za-z_0-9]*)\s*=')],
        'activity_ins_chat_group': [(root/'sharecfg/activity_ins_chat_group.lua', r'(?:_G\.)?pg\.base\.activity_ins_chat_group\[(\d+)\]\s*=')],
        'gallery_config': [(root/'sharecfg/gallery_config.lua', r'(?:_G\.)?pg\.base\.gallery_config\[(\d+)\]\s*=')],
        'music_collect_config': [(root/'sharecfg/music_collect_config.lua', r'(?:_G\.)?pg\.base\.music_collect_config\[(\d+)\]\s*=')],
        'soundstory_template': [(root/'sharecfg/soundstory_template.lua', r'(?:_G\.)?pg\.base\.soundstory_template\[(\d+)\]\s*=')],
        'storeup_data_template': [(root/'sharecfg/storeup_data_template.lua', r'(?:_G\.)?pg\.base\.storeup_data_template\[(\d+)\]\s*=')],
        'furniture_shop_template': [(root/'sharecfg/furniture_shop_template.lua', r'(?:_G\.)?pg\.base\.furniture_shop_template\[(\d+)\]\s*=')],
        'cartoon': [(root/'sharecfg/cartoon.lua', r'(?:_G\.)?pg\.base\.cartoon\[(\d+)\]\s*=')],
        'gameset': [(root/'sharecfg/gameset.lua', r'pg\.base\.gameset\.([A-Za-z_][A-Za-z_0-9]*)\s*=')],
        'commander_data_create_material': [(root/'sharecfg/commander_data_create_material.lua', r'(?:_G\.)?pg\.base\.commander_data_create_material\[(\d+)\]\s*=')],
        'commander_data_template': [(root/'sharecfg/commander_data_template.lua', r'(?:_G\.)?pg\.base\.commander_data_template\[(\d+)\]\s*=')],
        'commander_ability_template': [(root/'sharecfg/commander_ability_template.lua', r'(?:_G\.)?pg\.base\.commander_ability_template\[(\d+)\]\s*=')],
        'commander_ability_group': [(root/'sharecfg/commander_ability_group.lua', r'(?:_G\.)?pg\.base\.commander_ability_group\[(\d+)\]\s*=')],
        'game_room_template': [(root/'sharecfg/game_room_template.lua', r'pg\.base\.game_room_template\[(\d+)\]\s*=')],
        'furniture_data_template': [(root/'sharecfg/furniture_data_template.lua', r'(?:_G\.)?pg\.base\.furniture_data_template\[(\d+)\]\s*=')],
        'dorm_data_template': [(root/'sharecfg/dorm_data_template.lua', r'(?:_G\.)?pg\.base\.dorm_data_template\[(\d+)\]\s*=')],
        'gameroom_shop_template': [(root/'sharecfg/gameroom_shop_template.lua', r'pg\.base\.gameroom_shop_template\[(\d+)\]\s*=')],
        'activity_map_event_list': [(root/'sharecfg/activity_map_event_list.lua', r'pg\.base\.activity_map_event_list\[(\d+)\]\s*=')],
        'navalacademy_shoppingstreet_template': [(root/'sharecfg/navalacademy_shoppingstreet_template.lua', r'pg\.base\.navalacademy_shoppingstreet_template\[(\d+)\]\s*=')],
        'child2_site_normal': [(root/'sharecfg/child2_site_normal.lua', r'pg\.base\.child2_site_normal\[(\d+)\]\s*=')],
        'mini_game': [(root/'sharecfg/mini_game.lua', r'pg\.base\.mini_game\[(\d+)\]\s*=')],
        'mini_game_hub': [(root/'sharecfg/mini_game_hub.lua', r'pg\.base\.mini_game_hub\[(\d+)\]\s*=')],
        'survey_data_template': [(root/'sharecfg/survey_data_template.lua', r'(?:_G\.)?pg\.base\.survey_data_template\[(\d+)\]\s*=')],
        'battlepass_task_group': [(root/'sharecfg/battlepass_task_group.lua', r'(?:_G\.)?pg\.base\.battlepass_task_group\[(\d+)\]\s*=')],
        'mail_storeroom': [(root/'sharecfg/mail_storeroom.lua', r'pg\.base\.mail_storeroom\[(\d+)\]\s*=')],
        'activity_event_worldboss': [(root/'sharecfg/activity_event_worldboss.lua', r'(?:_G\.)?pg\.base\.activity_event_worldboss\[(\d+)\]\s*=')],
        'activity_event_pt': [(root/'sharecfg/activity_event_pt.lua', r'(?:_G\.)?pg\.base\.activity_event_pt\[(\d+)\]\s*=')],
        'activity_template': [(root/'sharecfg/activity_template.lua', r'(?:_G\.)?pg\.base\.activity_template\[(\d+)\]\s*=')],
        're_map_template': [(root/'sharecfg/re_map_template.lua', r'(?:_G\.)?pg\.base\.re_map_template\[(\d+)\]\s*=')],
        'activity_vote': [(root/'sharecfg/activity_vote.lua', r'(?:_G\.)?pg\.base\.activity_vote\[(\d+)\]\s*=')],
        'activity_partyinvitation_template': [(root/'sharecfg/activity_partyinvitation_template.lua', r'pg\.base\.activity_partyinvitation_template\[(\d+)\]\s*=')],
        'extraenemy_series_template': [(root/'sharecfg/extraenemy_series_template.lua', r'(?:_G\.)?pg\.base\.extraenemy_series_template\[(\d+)\]\s*=')],
        'extraenemy_template': [(root/'sharecfg/extraenemy_template.lua', r'(?:_G\.)?pg\.base\.extraenemy_template\[(\d+)\]\s*=')],
        'activity_ryza_recipe': [(root/'sharecfg/activity_ryza_recipe.lua', r'pg\.base\.activity_ryza_recipe\[(\d+)\]\s*=')],
        'activity_ryza_item': [(root/'sharecfg/activity_ryza_item.lua', r'pg\.base\.activity_ryza_item\[(\d+)\]\s*=')],
        'activity_ryza_recipe_circle': [(root/'sharecfg/activity_ryza_recipe_circle.lua', r'pg\.base\.activity_ryza_recipe_circle\[(\d+)\]\s*=')],
        'activity_ninja_buff': [(root/'sharecfg/activity_ninja_buff.lua', r'pg\.base\.activity_ninja_buff\[(\d+)\]\s*=')],
        'activity_ninja_building': [(root/'sharecfg/activity_ninja_building.lua', r'pg\.base\.activity_ninja_building\[(\d+)\]\s*=')],
        'activity_ninja_city': [(root/'sharecfg/activity_ninja_city.lua', r'pg\.base\.activity_ninja_city\[(\d+)\]\s*=')],
        'activity_ninja_enemy': [(root/'sharecfg/activity_ninja_enemy.lua', r'pg\.base\.activity_ninja_enemy\[(\d+)\]\s*=')],
        'compose_data_template': [(root/'sharecfg/compose_data_template.lua', r'(?:_G\.)?pg\.base\.compose_data_template\[(\d+)\]\s*=')],
        'equip_data_template': [(root/'sharecfgdata/equip_data_template.lua', r'(?:_G\.)?pg\.base\.equip_data_template\[(\d+)\]\s*=')],
        'ship_data_template': [(root/'sharecfgdata/ship_data_template.lua', r'(?:_G\.)?pg\.base\.ship_data_template\[(\d+)\]\s*=')],
        'ship_data_breakout': [(root/'sharecfg/ship_data_breakout.lua', r'(?:_G\.)?pg\.base\.ship_data_breakout\[(\d+)\]\s*=')],
        'equip_skin_template': [(root/'sharecfg/equip_skin_template.lua', r'(?:_G\.)?pg\.base\.equip_skin_template\[(\d+)\]\s*=')],
        'ship_data_statistics': [(root/'sharecfgdata/ship_data_statistics.lua', r'(?:_G\.)?pg\.base\.ship_data_statistics\[(\d+)\]\s*=')],
        'ship_skin_template': [(root/'sharecfgdata/ship_skin_template.lua', r'(?:_G\.)?pg\.base\.ship_skin_template\[(\d+)\]\s*=')] + [(p, r'\[(\d+)\]\s*=') for p in sorted((root/'sharecfg/ship_skin_template_sublist').glob('*.lua'))],
        'item_data_statistics': [(root/'sharecfgdata/item_data_statistics.lua', r'(?:_G\.)?pg\.base\.item_data_statistics\[(\d+)\]\s*=')],
        'spweapon_data_statistics': [(root/'sharecfgdata/spweapon_data_statistics.lua', r'(?:_G\.)?pg\.base\.spweapon_data_statistics\[(\d+)\]\s*=')],
        'spweapon_upgrade': [(root/'sharecfg/spweapon_upgrade.lua', r'(?:_G\.)?pg\.base\.spweapon_upgrade\[(\d+)\]\s*=')],
        'spweapon_type': [(root/'sharecfg/spweapon_type.lua', r'(?:_G\.)?pg\.base\.spweapon_type\[(\d+)\]\s*=')],
        'activity_shop_template': [(root/'sharecfg/activity_shop_template.lua', r'(?:_G\.)?pg\.base\.activity_shop_template\[(\d+)\]\s*=')],
        'month_shop_template': [(root/'sharecfg/month_shop_template.lua', r'(?:_G\.)?pg\.base\.month_shop_template\[(\d+)\]\s*=')],
        'quota_shop_template': [(root/'sharecfg/quota_shop_template.lua', r'(?:_G\.)?pg\.base\.quota_shop_template\[(\d+)\]\s*=')],
        'shop_template': [(root/'sharecfgdata/shop_template.lua', r'(?:_G\.)?pg\.base\.shop_template\[(\d+)\]\s*=')],
        'newserver_shop_template': [(root/'sharecfg/newserver_shop_template.lua', r'pg\.base\.newserver_shop_template\[(\d+)\]\s*=')],
        'blackfriday_shop_template': [(root/'sharecfg/blackfriday_shop_template.lua', r'pg\.base\.blackfriday_shop_template\[(\d+)\]\s*=')],
        'arena_data_shop': [(root/'sharecfg/arena_data_shop.lua', r'pg\.base\.arena_data_shop\[(\d+)\]\s*=')],
        'ship_data_group': [(root/'sharecfg/ship_data_group.lua', r'(?:_G\.)?pg\.base\.ship_data_group\[(\d+)\]\s*=')],
        'skill_data_template': [(root/'sharecfg/skill_data_template.lua', r'(?:_G\.)?pg\.base\.skill_data_template\[(\d+)\]\s*=')],
        'benefit_buff_template': [(root/'sharecfg/benefit_buff_template.lua', r'(?:_G\.)?pg\.base\.benefit_buff_template\[(\d+)\]\s*=')],
        'skill_need_exp': [(root/'sharecfg/skill_need_exp.lua', r'(?:_G\.)?pg\.base\.skill_need_exp\[(\d+)\]\s*=')],
        'tutorial_handbook_task': [(root/'sharecfg/tutorial_handbook_task.lua', r'(?:_G\.)?pg\.base\.tutorial_handbook_task\[(\d+)\]\s*=')],
        'ship_data_strengthen': [(root/'sharecfg/ship_data_strengthen.lua', r'(?:_G\.)?pg\.base\.ship_data_strengthen\[(\d+)\]\s*=')],
        'ship_data_trans': [(root/'sharecfg/ship_data_trans.lua', r'(?:_G\.)?pg\.base\.ship_data_trans\[(\d+)\]\s*=')],
        'ship_data_blueprint': [(root/'sharecfg/ship_data_blueprint.lua', r'(?:_G\.)?pg\.base\.ship_data_blueprint\[(\d+)\]\s*=')],
        'ship_strengthen_blueprint': [(root/'sharecfg/ship_strengthen_blueprint.lua', r'(?:_G\.)?pg\.base\.ship_strengthen_blueprint\[(\d+)\]\s*=')],
        'ship_meta_repair': [(root/'sharecfg/ship_meta_repair.lua', r'(?:_G\.)?pg\.base\.ship_meta_repair\[(\d+)\]\s*=')],
        'ship_strengthen_meta': [(root/'sharecfg/ship_strengthen_meta.lua', r'(?:_G\.)?pg\.base\.ship_strengthen_meta\[(\d+)\]\s*=')],
        'ship_transform': [(root/'sharecfg/ship_transform.lua', r'(?:_G\.)?pg\.base\.ship_transform\[(\d+)\]\s*=')],
        'transform_data_template': [(root/'sharecfg/transform_data_template.lua', r'(?:_G\.)?pg\.base\.transform_data_template\[(\d+)\]\s*=')],
        'intimacy_template': [(root/'sharecfg/intimacy_template.lua', r'(?:_G\.)?pg\.base\.intimacy_template\[(\d+)\]\s*=')],
        'ship_level': [(root/'sharecfg/ship_level.lua', r'(?:_G\.)?pg\.base\.ship_level\[(\d+)\]\s*=')],
        'dorm3d_ins_unlock': [(root/'sharecfg/dorm3d_ins_unlock.lua', r'pg\.base\.dorm3d_ins_unlock\[(\d+)\]\s*=')],
        'dorm3d_ins_chat_group': [(root/'sharecfg/dorm3d_ins_chat_group.lua', r'pg\.base\.dorm3d_ins_chat_group\[(\d+)\]\s*=')],
        'dorm3d_ins_chat_language': [(root/'sharecfg/dorm3d_ins_chat_language.lua', r'pg\.base\.dorm3d_ins_chat_language\[(\d+)\]\s*=')],
        'dorm3d_ins_telephone_group': [(root/'sharecfg/dorm3d_ins_telephone_group.lua', r'pg\.base\.dorm3d_ins_telephone_group\[(\d+)\]\s*=')],
        'dorm3d_ins_template': [(root/'sharecfg/dorm3d_ins_template.lua', r'pg\.base\.dorm3d_ins_template\[(\d+)\]\s*=')],
        'dorm3d_ins_player_template': [(root/'sharecfg/dorm3d_ins_player_template.lua', r'pg\.base\.dorm3d_ins_player_template\[(\d+)\]\s*=')],
        'dorm3d_collection_template': [(root/'sharecfg/dorm3d_collection_template.lua', r'pg\.base\.dorm3d_collection_template\[(\d+)\]\s*=')],
        'dorm3d_dialogue_group': [(root/'sharecfg/dorm3d_dialogue_group.lua', r'pg\.base\.dorm3d_dialogue_group\[(\d+)\]\s*=')],
        'dorm3d_rooms': [(root/'sharecfg/dorm3d_rooms.lua', r'pg\.base\.dorm3d_rooms\[(\d+)\]\s*=')],
        'dorm3d_dorm_template': [(root/'sharecfg/dorm3d_dorm_template.lua', r'pg\.base\.dorm3d_dorm_template\[(\d+)\]\s*=')],
        'dorm3d_favor': [(root/'sharecfg/dorm3d_favor.lua', r'pg\.base\.dorm3d_favor\[(\d+)\]\s*=')],
        'dorm3d_favor_trigger': [(root/'sharecfg/dorm3d_favor_trigger.lua', r'pg\.base\.dorm3d_favor_trigger\[(\d+)\]\s*=')],
        'dorm3d_gift': [(root/'sharecfg/dorm3d_gift.lua', r'pg\.base\.dorm3d_gift\[(\d+)\]\s*=')],
        'dorm3d_furniture_template': [(root/'sharecfg/dorm3d_furniture_template.lua', r'pg\.base\.dorm3d_furniture_template\[(\d+)\]\s*=')],
        'dorm3d_furniture_slot_template': [(root/'sharecfg/dorm3d_furniture_slot_template.lua', r'pg\.base\.dorm3d_furniture_slot_template\[(\d+)\]\s*=')],
        'dorm3d_set': [(root/'sharecfg/dorm3d_set.lua', r'pg\.base\.dorm3d_set\.([A-Za-z_][A-Za-z0-9_]*)\s*=')],
        'weekly_task_template': [(root/'sharecfg/weekly_task_template.lua', r'(?:_G\.)?pg\.base\.weekly_task_template\[(\d+)\]\s*=')],
        'technology_data_template': [(root/'sharecfg/technology_data_template.lua', r'(?:_G\.)?pg\.base\.technology_data_template\[(\d+)\]\s*=')],
        'task_data_template': [(root/'sharecfgdata/task_data_template.lua', r'(?:_G\.)?pg\.base\.task_data_template\[(\d+)\]\s*=')],
        'activity_re': [(root/'sharecfg/activity_re.lua', r'(?:_G\.)?pg\.base\.activity_re\[(\d+)\]\s*=')],
        'activity_re_timer': [(root/'sharecfg/activity_re_timer.lua', r'(?:_G\.)?pg\.base\.activity_re_timer\[(\d+)\]\s*=')],
        'world_task_data': [(root/'sharecfg/world_task_data.lua', r'pg\.base\.world_task_data\[(\d+)\]\s*=')],
        'world_target_data': [(root/'sharecfg/world_target_data.lua', r'pg\.base\.world_target_data\[(\d+)\]\s*=')],
        'world_chapter_colormask': [(root/'sharecfg/world_chapter_colormask.lua', r'pg\.base\.world_chapter_colormask\[(\d+)\]\s*=')],
        'world_item_data_template': [(root/'sharecfg/world_item_data_template.lua', r'pg\.base\.world_item_data_template\[(\d+)\]\s*=')],
        'world_goods_data': [(root/'sharecfg/world_goods_data.lua', r'pg\.base\.world_goods_data\[(\d+)\]\s*=')],
        'world_newshop_data': [(root/'sharecfg/world_newshop_data.lua', r'pg\.base\.world_newshop_data\[(\d+)\]\s*=')],
        'world_port_data': [(root/'sharecfg/world_port_data.lua', r'pg\.base\.world_port_data\[(\d+)\]\s*=')],
        'chapter_auto_statistics': [(root/'sharecfg/chapter_auto_statistics.lua', r'pg\.base\.chapter_auto_statistics\[(\d+)\]\s*=')],
        'item_virtual_data_statistics': [(root/'sharecfgdata/item_virtual_data_statistics.lua', r'(?:_G\.)?pg\.base\.item_virtual_data_statistics\[(\d+)\]\s*=')],
        'expedition_daily_template': [(root/'sharecfg/expedition_daily_template.lua', r'(?:_G\.)?pg\.base\.expedition_daily_template\[(\d+)\]\s*=')],
        'expedition_data_template': [(root/'sharecfgdata/expedition_data_template.lua', r'(?:_G\.)?pg\.base\.expedition_data_template\[(\d+)\]\s*=')],
        'chapter_template': [(root/'sharecfgdata/chapter_template.lua', r'(?:_G\.)?pg\.base\.chapter_template\[(\d+)\]\s*=')],
        'world_auto_statistics': [(root/'sharecfg/world_auto_statistics.lua', r'pg\.base\.world_auto_statistics\[(\d+)\]\s*=')],
    }
    for name in ('ship_data_create_material', 'ship_data_by_type', 'ship_data_by_star',
                 'return_sign_template', 'return_pt_template', 'return_task_template'):
        path = root/'sharecfg'/f'{name}.lua'
        if path.exists():
            jobs[name] = [(path, rf'(?:_G\.)?pg\.base\.{name}\[(\d+)\]\s*=')]
    for name in ('user_level', 'player_resource', 'tutorial_handbook_task'):
        path = root/'sharecfg'/f'{name}.lua'
        if path.exists():
            jobs[name] = [(path, rf'(?:_G\.)?pg\.base\.{name}\[(\d+)\]\s*=')]
    medal_goods = root/'sharecfg/honormedal_goods_list.lua'
    if medal_goods.exists():
        jobs['honormedal_goods_list'] = [(medal_goods, r'pg\.base\.honormedal_goods_list\[(\d+)\]\s*=')]
    medal_template = root/'sharecfg/medal_template.lua'
    if medal_template.exists():
        jobs['medal_template'] = [(medal_template, r'(?:_G\.)?pg\.base\.medal_template\[(\d+)\]\s*=')]
    for name in ('island_chara_template', 'island_chara_level', 'island_chara_skill', 'island_buff_template', 'island_level', 'island_prosperity', 'island_storage_level',
                 'island_technology_template', 'island_furniture_template', 'island_item_data_template', 'island_ability_template',
                 'island_shop_template', 'island_shop_normal_template', 'island_shop_goods',
                 'island_season', 'island_dress_template', 'island_dress_colordiff_template', 'island_skin_colordiff_template', 'island_task', 'island_task_target', 'island_speedup_ticket', 'island_drop_time_set', 'island_achievement', 'island_illustrated_guide', 'island_collection_reward', 'island_fish', 'island_fish_point', 'island_exchange_template', 'island_order', 'island_order_favor', 'island_order_list', 'island_order_price', 'island_manage_restaurant', 'island_manage_assistant', 'island_manage_rank', 'island_production_slot', 'island_formula'):
        path = root/'sharecfg'/f'{name}.lua'
        if path.exists():
            jobs[name] = [(path, rf'(?:_G\.)?pg\.base\.{name}\[(\d+)\]\s*=')]
    for name in ('island_wild_gather', 'island_collect_fragment', 'island_world_objects', 'activity_map_event_list'):
        path = root/'sharecfg'/f'{name}.lua'
        if path.exists():
            jobs[name] = [(path, rf'(?:_G\.)?pg\.base\.{name}\[(\d+)\]\s*=')]
    island_set = root/'sharecfg/island_set.lua'
    if island_set.exists():
        jobs['island_set'] = [(island_set, r'pg\.base\.island_set\.([A-Za-z_][A-Za-z_0-9]*)\s*=')]
    outputs = {}
    all_skipped = []
    for name, files in jobs.items():
        if name in {'activity_event_pt', 'activity_event_worldboss', 'activity_ins_chat_group', 'activity_ins_language', 'activity_ins_npc_template', 'activity_ins_template', 'activity_map_event_list', 'activity_ninja_buff', 'activity_ninja_building', 'activity_ninja_city', 'activity_ninja_enemy', 'activity_partyinvitation_template', 'activity_re', 'activity_re_timer', 'activity_ryza_item', 'activity_ryza_recipe', 'activity_ryza_recipe_circle', 'activity_shop_template', 'activity_template', 'activity_vote', 'arena_data_shop', 'battlepass_task_group', 'blackfriday_shop_template', 'cartoon', 'child2_site_normal', 'collection_template', 'commander_ability_group', 'commander_ability_template', 'commander_data_create_material', 'commander_data_template', 'compose_data_template', 'dorm_data_template', 'equip_data_template', 'equip_skin_template', 'extraenemy_series_template', 'extraenemy_template', 'furniture_data_template', 'furniture_shop_template', 'gallery_config', 'game_room_template', 'gameroom_shop_template', 'lover_character_template', 'lover_letter_content', 'lover_reward', 'mail_storeroom', 'mini_game', 'mini_game_hub', 'month_shop_template', 'music_collect_config', 'navalacademy_shoppingstreet_template', 'newserver_shop_template', 'quota_shop_template', 're_map_template', 'ship_data_blueprint', 'ship_data_breakout', 'ship_data_trans', 'ship_meta_repair', 'ship_strengthen_blueprint', 'ship_strengthen_meta', 'shop_template', 'soundstory_template', 'storeup_data_template', 'survey_data_template'} and not files[0][0].exists():
            continue
        if (name.startswith('dorm3d_') or name in {'spweapon_data_statistics', 'spweapon_upgrade', 'spweapon_type', 'task_data_template', 'weekly_task_template', 'world_task_data', 'world_item_data_template', 'world_goods_data', 'world_newshop_data', 'world_port_data', 'world_target_data', 'world_chapter_colormask', 'skill_need_exp', 'tutorial_handbook_task', 'chapter_auto_statistics', 'chapter_template', 'world_auto_statistics', 'benefit_buff_template', 'technology_data_template', 'expedition_daily_template', 'expedition_data_template', 'item_virtual_data_statistics'}) and not any(path.exists() for path, _ in files):
            continue
        records = {}; skipped = []
        for path, pattern in files:
            data, ignored = extract(path, pattern); records.update(data); skipped.extend(ignored)
        ordered = {k: records[k] for k in sorted(records, key=lambda x: (not x.isdigit(), int(x) if x.isdigit() else x))}
        outputs[name+'.json'] = json.dumps(stringify_keys(ordered), ensure_ascii=False, sort_keys=True, separators=(',', ':'))+'\n'
        for key, reason in sorted(skipped, key=lambda item: (item[0], item[1])):
            all_skipped.append((name, key, reason))
        print(f'{name}: rows={len(ordered)} skipped={len(skipped)}')
    world_path = root/'sharecfg/island_world_objects.lua'
    if world_path.exists() and 'island_set.json' in outputs:
        settings = json.loads(outputs['island_set.json'])
        spawn_ids = sorted({settings[key]['key_value_int']
                            for key in ('initial_spawn_point', 'initial_visitor_spawn_point')
                            if key in settings})
        if spawn_ids:
            pattern = '|'.join(map(str, spawn_ids))
            rows, skipped = extract(world_path, rf'pg\.base\.island_world_objects\[({pattern})\]\s*=')
            outputs['island_spawn_points.json'] = json.dumps(stringify_keys(rows), sort_keys=True, separators=(',', ':'))+'\n'
            all_skipped.extend(('island_spawn_points', key, reason) for key, reason in skipped)
            print(f'island_spawn_points: rows={len(rows)} skipped={len(skipped)}')
    meta_path = root/'sharecfg/ship_meta_breakout.lua'
    if meta_path.exists():
        match = re.search(r'pg\.ship_meta_breakout\.all\s*=\s*(\{[^}]*\})', meta_path.read_text(encoding='utf-8'))
        if not match:
            raise ParseError('ship_meta_breakout.all missing')
        meta = parse(match.group(1))
        outputs['ship_meta_breakout.json'] = json.dumps(stringify_keys(meta), sort_keys=True, separators=(',', ':'))+'\n'
        print(f'ship_meta_breakout: rows={len(meta)} skipped=0')
        rows, skipped = extract(meta_path, r'pg\.base\.ship_meta_breakout\[(\d+)\]\s*=')
        outputs['ship_meta_breakout_rows.json'] = json.dumps(stringify_keys(rows), sort_keys=True, separators=(',', ':'))+'\n'
        all_skipped.extend(('ship_meta_breakout_rows', key, reason) for key, reason in skipped)
        print(f'ship_meta_breakout_rows: rows={len(rows)} skipped={len(skipped)}')
    skilltask_path = root/'sharecfg/ship_meta_skilltask.lua'
    if skilltask_path.exists():
        rows, skipped = extract(skilltask_path, r'pg\.base\.ship_meta_skilltask\[(\d+)\]\s*=')
        outputs['ship_meta_skilltask.json'] = json.dumps(stringify_keys(rows), sort_keys=True, separators=(',', ':'))+'\n'
        all_skipped.extend(('ship_meta_skilltask', key, reason) for key, reason in skipped)
        print(f'ship_meta_skilltask: rows={len(rows)} skipped={len(skipped)}')
    install_outputs(args.out, outputs)
    for name, key, reason in sorted(all_skipped):
        print(f'{name}: key={key} reason={reason}', file=sys.stderr)
    if all_skipped and not args.allow_skipped:
        print(f'total skipped={len(all_skipped)}', file=sys.stderr)
        return 2
    return 0

if __name__ == '__main__': raise SystemExit(main())
