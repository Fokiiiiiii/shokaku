use crate::{
    inventory::ledger::{self as inventory, Drop, DropKind, Inventory},
    login::{Region, projection, roster::Roster},
    network::router::{Commander, Ctx, Push, Reply},
    player::gamedata::GameData,
    player::{document::PlayerDocument, store::StoreError},
    proto::{
        Cs11100, Idtimeinfo, PlayerInfo, Resource, Sc11003, Sc11004, Sc11101, Sc12010, Sc12042,
        Sc12201, Sc50101, Shipinfo,
    },
    protocol::{Frame, read_frame},
    ship::grant::{
        self as ship_grant, GrantConfig, Maximum, Retrofit, ShipMode, ShipSelection, SkinMode,
        SkinSelection,
    },
    wire::WireMessage,
};
use prost::Message;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const SHIP_LIMIT: usize = 4096;
const SKIN_LIMIT: usize = 4096;
const HELP: &str = "/help コマンド一覧
/ship add <ID|艦名|all>　例 /ship add モロトフ
/skin add <ID|名前|all>
/item add <ID|名前> [数量]　例 /item add 燃料貯蔵箱（500） 5
/mail send <ID|名前> [数量]
/res add <ID|資源名> <数量>　例 /res add 資金 10000
/level set <レベル>
/chapter clear <章> [章]　例 /chapter clear 1-1 7-4
/chapter clear all
/ship find <文字>　/skin find [文字]　/item find [文字]
/event list <文字>　/event on <ID|名前> [日数]　/event off <ID|名前>
/equip add <ID|名前> [数量]　/equip find <文字>
/ship max <ID|艦名|all>
課金商品は翔鶴で無料受け取り（無効化: SHOKAKU_FREE_CHARGE=0）";

pub(crate) fn region(ctx: &Ctx<'_>) -> Region {
    ctx.snapshot
        .map_or(Region::Jp, |snapshot| snapshot.region())
}

pub(crate) fn localized(ctx: &Ctx<'_>, texts: [&'static str; 5]) -> &'static str {
    texts[match region(ctx) {
        Region::Jp => 0,
        Region::En => 1,
        Region::Cn => 2,
        Region::Tw => 3,
        Region::Kr => 4,
    }]
}

fn help(ctx: &Ctx<'_>) -> String {
    let text = localized(
        ctx,
        [
            HELP,
            "/help Commands\n/ship add <ID|name|all>\n/skin add <ID|name|all>\n/item add <ID|name> [amount]\n/res add <ID|name> <amount> e.g. /res add Gold 10000\n/level set <level>\n/chapter clear <stage> [stage] e.g. /chapter clear 1-1 7-4\n/chapter clear all\n/ship find <text>  /skin find [text]  /item find [text]\n/event list <text>  /event on <ID|name> [days]  /event off <ID|name>\n/equip add <ID|name> [amount]  /equip find <text>\n/ship max <ID|name|all>",
            "/help 命令列表\n/ship add <ID|舰名|all>\n/skin add <ID|名称|all>\n/item add <ID|名称> [数量]\n/res add <ID|资源名> <数量> 例如 /res add 物资 10000\n/level set <等级>\n/chapter clear <关卡> [关卡] 例如 /chapter clear 1-1 7-4\n/chapter clear all\n/ship find <文字>  /skin find [文字]  /item find [文字]\n/event list <文字>　/event on <ID|名称> [天数]　/event off <ID|名称>\n/equip add <ID|名称> [数量]　/equip find <文字>\n/ship max <ID|舰名|all>",
            "/help 指令列表\n/ship add <ID|艦名|all>\n/skin add <ID|名稱|all>\n/item add <ID|名稱> [數量]\n/res add <ID|資源名> <數量> 例如 /res add 物資 10000\n/level set <等級>\n/chapter clear <關卡> [關卡] 例如 /chapter clear 1-1 7-4\n/chapter clear all\n/ship find <文字>  /skin find [文字]  /item find [文字]\n/event list <文字>　/event on <ID|名稱> [天數]　/event off <ID|名稱>\n/equip add <ID|名稱> [數量]　/equip find <文字>\n/ship max <ID|艦名|all>",
            "/help 명령 목록\n/ship add <ID|함선명|all>\n/skin add <ID|이름|all>\n/item add <ID|이름> [수량]\n/res add <ID|자원명> <수량> 예: /res add 물자 10000\n/level set <레벨>\n/chapter clear <스테이지> [스테이지] 예: /chapter clear 1-1 7-4\n/chapter clear all\n/ship find <문자>  /skin find [문자]  /item find [문자]\n/event list <문자>　/event on <ID|이름> [일수]　/event off <ID|이름>\n/equip add <ID|이름> [수량]　/equip find <문자>\n/ship max <ID|함선명|all>",
        ],
    );
    if matches!(region(ctx), Region::Jp) {
        text.into()
    } else {
        format!("{text}\n/mail send <ID|name> [amount]")
    }
}

pub(crate) fn invalid(ctx: &Ctx<'_>) -> &'static str {
    localized(
        ctx,
        [
            "入力を確認してください。書式は /help。",
            "Check your input. See /help.",
            "请检查输入。格式见 /help。",
            "請檢查輸入。格式見 /help。",
            "입력을 확인하세요. 형식은 /help.",
        ],
    )
}

pub(crate) fn unavailable(ctx: &Ctx<'_>) -> &'static str {
    localized(
        ctx,
        [
            "ゲームデータまたは保存データを更新できませんでした。",
            "Could not update game or save data.",
            "无法更新游戏数据或存档。",
            "無法更新遊戲資料或存檔。",
            "게임 데이터 또는 저장 데이터를 업데이트할 수 없습니다.",
        ],
    )
}

fn granted(ctx: &Ctx<'_>) -> &'static str {
    localized(
        ctx,
        ["付与しました", "Granted", "已发放", "已發放", "지급 완료"],
    )
}

fn owned(ctx: &Ctx<'_>) -> &'static str {
    localized(
        ctx,
        [
            "すでに所持しています。",
            "Already owned.",
            "已拥有。",
            "已持有。",
            "이미 보유 중입니다.",
        ],
    )
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct GmProgress {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commander_level: Option<u32>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub ships: BTreeMap<u32, Vec<u8>>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub skins: BTreeSet<u32>,
}

impl GmProgress {
    pub(crate) fn valid(&self) -> bool {
        self.commander_level.is_none_or(|level| level > 0)
            && self.ships.len() <= SHIP_LIMIT
            && self.ships.iter().all(|(&id, bytes)| {
                id != 0
                    && bytes.len() <= 16_384
                    && Shipinfo::decode(bytes.as_slice())
                        .is_ok_and(|ship| ship.id == id && ship.template_id != 0)
            })
            && self.skins.len() <= SKIN_LIMIT
            && !self.skins.contains(&0)
    }
}

#[derive(Clone, PartialEq, Message)]
struct Sc10999 {
    #[prost(uint32, required, tag = "1")]
    reason: u32,
}

pub(crate) fn response(result: u32, msg: impl Into<String>) -> Reply<Sc11101> {
    Sc11101 {
        result,
        msg: Some(msg.into()),
    }
    .into()
}

pub(crate) fn command(
    ctx: &Ctx<'_>,
    commander: Commander,
    request: Cs11100,
) -> Option<Reply<Sc11101>> {
    let text = std::iter::once(request.cmd.as_str())
        .chain(
            [&request.arg1, &request.arg2, &request.arg3, &request.arg4]
                .into_iter()
                .filter_map(|part| part.as_deref()),
        )
        .collect::<Vec<_>>()
        .join(" ");
    let reply = match request.cmd.as_str() {
        "is_gm" => return Some(response(0, "CMD:is_gm Result:ok")),
        "kick" => {
            return Some(
                response(0, "CMD:kick Result:ok").with_push(10999, &Sc10999 { reason: 199 }),
            );
        }
        "time" | "nowtime" => {
            return crate::social::survey_packets::gm_command(ctx, commander, request)
                .map(Reply::from);
        }
        "into" => {
            let valid = request
                .arg1
                .as_deref()
                .and_then(|s| s.parse::<u32>().ok())
                .is_some_and(|id| {
                    id > 0
                        && ctx
                            .gamedata
                            .is_none_or(|data| data.expedition(id).is_some())
                });
            return Some(if valid {
                response(0, "CMD:into Result:ok")
            } else {
                response(1, invalid(ctx))
            });
        }
        "world" if request.arg1.as_deref() == Some("reset") => change(ctx, commander, |doc| {
            doc.world = None;
            Ok(response(
                0,
                localized(
                    ctx,
                    [
                        "セイレーン作戦を初期化しました。再ログインで反映されます。",
                        "Operation Siren reset. Relog to apply.",
                        "大型作战已重置。重新登录后生效。",
                        "大型作戰已重置。重新登入後生效。",
                        "대형 작전을 초기화했습니다. 다시 로그인하면 적용됩니다.",
                    ],
                ),
            ))
        }),
        _ => execute(ctx, commander, &text),
    };
    Some(world_reply(ctx, reply))
}

fn world_reply(ctx: &Ctx<'_>, mut reply: Reply<Sc11101>) -> Reply<Sc11101> {
    if let Some(player) = ctx
        .snapshot
        .and_then(|snapshot| Sc11003::decode(snapshot.payload(11003)?).ok())
    {
        for content in
            crate::gm::friend::message_parts(reply.response.msg.as_deref().unwrap_or_default())
        {
            let message = Sc50101 {
                player: PlayerInfo {
                    id: player.id,
                    name: player.name.clone(),
                    lv: player.level,
                    display: player.display.clone(),
                },
                r#type: 1,
                content: format!("[GM] {content}"),
            };
            reply.pushes.push(Push {
                packet_id: 50101,
                payload: message.encode_to_vec(),
            });
        }
    }
    reply
}

pub(crate) fn normalize(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            '０'..='９' => char::from(b'0' + (u32::from(ch) - u32::from('０')) as u8),
            '／' => '/',
            '＄' => '$',
            _ => ch,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    Ship,
    Skin,
    Item,
    Resource,
}

pub(crate) fn names(data: &GameData, target: Target) -> Vec<(u32, &str)> {
    match target {
        Target::Ship => {
            let mut names = BTreeMap::new();
            for template in data.ship_templates() {
                if data.ship_group(template.group_type).is_some()
                    && let Some(stats) = data.ship_statistics(template.id)
                {
                    names
                        .entry(template.group_type)
                        .or_insert(stats.name.as_str());
                }
            }
            names.into_iter().collect()
        }
        Target::Skin => data
            .skins()
            .into_iter()
            .map(|skin| (skin.id, skin.name.as_str()))
            .collect(),
        Target::Item => data
            .items()
            .map(|item| (item.id, item.name.as_str()))
            .collect(),
        Target::Resource => data
            .player_resources
            .iter()
            .flat_map(|(&id, row)| {
                let key = row.get("name").and_then(serde_json::Value::as_str);
                let item = row
                    .get("itemid")
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|id| u32::try_from(id).ok())
                    .and_then(|id| data.item(id));
                key.into_iter()
                    .chain(item.map(|item| item.name.as_str()))
                    .map(move |name| (id, name))
            })
            .collect(),
    }
}

pub(crate) fn name_matches(ctx: &Ctx<'_>, matches: &[(u32, &str)], result: u32) -> Reply<Sc11101> {
    if matches.is_empty() {
        return response(
            1,
            localized(
                ctx,
                [
                    "見つかりません。",
                    "No matches.",
                    "未找到。",
                    "未找到。",
                    "결과가 없습니다.",
                ],
            ),
        );
    }
    let heading = if result == 0 {
        localized(
            ctx,
            ["検索結果", "Matches", "搜索结果", "搜尋結果", "검색 결과"],
        )
    } else {
        localized(
            ctx,
            [
                "同名の候補があります。IDを指定してください。",
                "Multiple matches. Specify the ID.",
                "存在同名候选，请指定 ID。",
                "存在同名候選，請指定 ID。",
                "같은 이름이 여러 개입니다. ID를 지정하세요.",
            ],
        )
    };
    let mut lines = vec![format!("{heading} ({})", matches.len())];
    lines.extend(
        matches
            .iter()
            .take(8)
            .map(|(id, name)| format!("{id} {name}")),
    );
    response(result, lines.join("\n"))
}

pub(crate) fn execute(ctx: &Ctx<'_>, commander: Commander, text: &str) -> Reply<Sc11101> {
    let text = normalize(text);
    let text = text.strip_prefix(['/', '$']).unwrap_or(&text).trim_start();
    let mut parts = text.splitn(3, ' ');
    let subject = parts.next().unwrap_or_default().to_ascii_lowercase();
    let verb = parts.next().unwrap_or_default().to_ascii_lowercase();
    let args = parts.next().unwrap_or_default();
    let valid_number = |number: &str| number.parse::<u32>().ok().filter(|n| *n > 0);

    match (subject.as_str(), verb.as_str()) {
        ("help", "") => return response(0, help(ctx)),
        ("equip", _) => return crate::gm::equipment::command(ctx, commander, &verb, args),
        ("ship", "max") => {
            return change(ctx, commander, |doc| {
                crate::gm::ship_max::run(ctx, doc, args)
            });
        }
        ("event", _) => return crate::gm::event::command(ctx, commander, &verb, args),
        ("chapter", "clear") => {
            return change(ctx, commander, |doc| {
                crate::gm::chapter::clear(ctx, doc, args)
            });
        }
        ("clear", _) => {
            let args = text.split_once(' ').map_or("", |(_, args)| args);
            return change(ctx, commander, |doc| {
                crate::gm::chapter::clear(ctx, doc, args)
            });
        }
        ("level", "set") => {
            return match valid_number(args) {
                Some(level) => change(ctx, commander, |doc| set_level(ctx, commander, doc, level)),
                None => response(1, invalid(ctx)),
            };
        }
        _ => {}
    }

    let send_mail = subject == "mail" && verb == "send";
    let target = match subject.as_str() {
        "ship" => Target::Ship,
        "skin" => Target::Skin,
        "item" => Target::Item,
        "mail" if send_mail => Target::Item,
        "res" => Target::Resource,
        _ => return response(1, invalid(ctx)),
    };
    let Some(data) = ctx.gamedata else {
        return response(1, unavailable(ctx));
    };
    if verb == "find" && target != Target::Resource {
        let query = args.to_lowercase();
        let matches = names(data, target)
            .into_iter()
            .filter(|(id, name)| {
                id.to_string().contains(&query) || normalize(name).to_lowercase().contains(&query)
            })
            .collect::<Vec<_>>();
        return name_matches(ctx, &matches, 0);
    }
    if (verb != "add" && !send_mail) || args.is_empty() {
        return response(1, invalid(ctx));
    }
    let (args, perfect) = match (target, args.rsplit_once(' ')) {
        (Target::Ship, Some((rest, word)))
            if word.eq_ignore_ascii_case("max") && !rest.trim().is_empty() =>
        {
            (rest.trim(), true)
        }
        _ => (args, false),
    };
    if args.eq_ignore_ascii_case("all") {
        match target {
            Target::Ship => {
                return change(ctx, commander, |doc| grant_ships(ctx, doc, None, perfect));
            }
            Target::Skin => return change(ctx, commander, |doc| grant_skins(ctx, doc, None)),
            _ => {}
        }
    }
    let (key, count) = match target {
        Target::Item | Target::Resource => match args.rsplit_once(' ') {
            Some((key, count)) if count.bytes().all(|byte| byte.is_ascii_digit()) => {
                (key, valid_number(count))
            }
            _ => (args, (target == Target::Item).then_some(1)),
        },
        _ => (args, Some(1)),
    };
    let Some(count) = count else {
        return response(1, invalid(ctx));
    };
    let id = if let Some(id) = valid_number(key) {
        id
    } else {
        let key = key.to_lowercase();
        let matches = names(data, target)
            .into_iter()
            .filter(|(_, name)| normalize(name).to_lowercase() == key)
            .collect::<BTreeMap<_, _>>()
            .into_iter()
            .collect::<Vec<_>>();
        match matches.as_slice() {
            [(id, _)] => *id,
            [] if target == Target::Resource => match resource_alias(ctx, &key) {
                Some(id) => id,
                None => return name_matches(ctx, &matches, 1),
            },
            _ => return name_matches(ctx, &matches, 1),
        }
    };
    change(ctx, commander, |doc| match target {
        Target::Ship => grant_ships(ctx, doc, Some(id), perfect),
        Target::Skin => grant_skins(ctx, doc, Some(id)),
        Target::Item if send_mail => {
            let item = data.item(id).ok_or_else(|| invalid(ctx))?;
            let now = ctx.clock.unix_seconds();
            let counts = doc
                .mailbox
                .get_or_insert_with(Default::default)
                .send_item(now, id, &item.name, count)
                .ok_or_else(|| unavailable(ctx))?;
            let sent = localized(
                ctx,
                [
                    "送信しました",
                    "Mail sent",
                    "邮件已发送",
                    "郵件已送出",
                    "메일 발송 완료",
                ],
            );
            Ok(response(0, format!("{sent}: {} ×{count}", item.name)).with_push(30001, &counts))
        }
        Target::Item if data.item(id).is_some() => {
            update_inventory(ctx, doc, DropKind::Item, id, count, false)
        }
        Target::Resource if data.player_resources.contains_key(&id) => {
            update_inventory(ctx, doc, DropKind::Resource, id, count, false)
        }
        _ => Err(invalid(ctx)),
    })
}

fn resource_alias(ctx: &Ctx<'_>, key: &str) -> Option<u32> {
    [
        (1, localized(ctx, ["資金", "gold", "物资", "物資", "물자"])),
        (2, localized(ctx, ["燃料", "oil", "石油", "石油", "연료"])),
        (
            14,
            localized(
                ctx,
                [
                    "無償ダイヤ",
                    "free gems",
                    "免费钻石",
                    "免費鑽石",
                    "무료 다이아",
                ],
            ),
        ),
    ]
    .into_iter()
    .find_map(|(id, name)| (name == key).then_some(id))
}

pub(crate) fn change(
    ctx: &Ctx<'_>,
    commander: Commander,
    update: impl FnOnce(&mut PlayerDocument) -> Result<Reply<Sc11101>, &'static str>,
) -> Reply<Sc11101> {
    match ctx
        .player_state
        .and_then(|state| state.write(Some(commander.0), update))
    {
        Some(Ok(reply)) => reply,
        Some(Err(StoreError::Rejected(msg))) => response(1, msg),
        _ => response(1, unavailable(ctx)),
    }
}

fn game_data<'a>(ctx: &Ctx<'a>) -> Result<&'a GameData, &'static str> {
    ctx.gamedata.ok_or_else(|| unavailable(ctx))
}

pub(crate) fn update_inventory(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    kind: DropKind,
    id: u32,
    count: u32,
    set: bool,
) -> Result<Reply<Sc11101>, &'static str> {
    let snapshot = ctx.snapshot.ok_or_else(|| unavailable(ctx))?;
    let base = Inventory::starting(snapshot).ok_or_else(|| unavailable(ctx))?;
    let ledger = doc.inventory.clone().unwrap_or_default();
    let ledger = if set {
        base.set_count(&ledger, kind.clone(), id, count)
    } else {
        base.grant(
            &ledger,
            &[Drop {
                kind: kind.clone(),
                id,
                count: u64::from(count),
            }],
        )
    }
    .map_err(|_| unavailable(ctx))?;
    let effective = base.effective(&ledger);
    let total = if set {
        u64::from(count)
    } else {
        effective.balance(kind.clone(), id)
    };
    if u32::try_from(total).is_err() {
        return Err(invalid(ctx));
    }
    let reply = if set {
        response(0, format!("{id} = {total}"))
    } else {
        response(0, format!("{}: {id} ×{count} (→ {total})", granted(ctx)))
    };
    let reply = if kind == DropKind::Resource {
        let player = snapshot.payload(11003).ok_or_else(|| unavailable(ctx))?;
        let payload =
            inventory::project_resources(player, &effective).ok_or_else(|| unavailable(ctx))?;
        let player = Sc11003::decode(payload.as_slice()).map_err(|_| unavailable(ctx))?;
        let mut resource_list = player.resource_list;
        if set && !resource_list.iter().any(|resource| resource.r#type == id) {
            resource_list.push(Resource {
                r#type: id,
                num: count,
            });
        }
        reply.with_push(11004, &Sc11004 { resource_list })
    } else {
        let payload = inventory::project_items(
            snapshot.payload(15001).ok_or_else(|| unavailable(ctx))?,
            &effective,
        )
        .ok_or_else(|| unavailable(ctx))?;
        with_payload(reply, 15001, payload)
    };
    doc.inventory = Some(ledger);
    Ok(reply)
}

pub(crate) fn grant_ships(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    id: Option<u32>,
    perfect: bool,
) -> Result<Reply<Sc11101>, &'static str> {
    let data = game_data(ctx)?;
    let snapshot = ctx.snapshot.ok_or_else(|| unavailable(ctx))?;
    let roster = Roster::new(snapshot, ctx.grant, doc);
    let owned_groups: BTreeSet<u32> = roster
        .owned_ship_templates()
        .into_iter()
        .chain(doc.meta_ship_updates.iter().filter_map(|(id, bytes)| {
            if !roster.owned_ids().contains(id) {
                return None;
            }
            Shipinfo::decode(bytes.as_slice())
                .ok()
                .map(|ship| ship.template_id)
        }))
        .filter_map(|id| data.ship_template(id))
        .map(|template| template.group_type)
        .collect();
    let next = roster
        .owned_ids()
        .iter()
        .chain(snapshot.owned_ship_ids())
        .chain(&doc.retired_ships)
        .chain(&doc.ship_advancement_removed)
        .chain(doc.meta_ship_updates.keys())
        .max()
        .copied()
        .unwrap_or_default()
        .checked_add(1)
        .ok_or_else(|| unavailable(ctx))?;
    let mut exact = None;
    let groups = if let Some(id) = id {
        let group = if data.ship_group(id).is_some() {
            id
        } else {
            let template = data.ship_template(id).ok_or_else(|| invalid(ctx))?;
            exact = Some(id);
            template.group_type
        };
        if owned_groups.contains(&group) {
            return Err(owned(ctx));
        }
        vec![group]
    } else {
        data.ship_groups()
            .into_iter()
            .filter_map(|group| group.group_type)
            .filter(|group| {
                !owned_groups.contains(group) && !data.templates_of_group(*group).is_empty()
            })
            .collect()
    };
    if groups.is_empty() {
        return Ok(response(0, owned(ctx)));
    }
    let id_offset = next.saturating_sub(groups.iter().copied().min().unwrap_or(0));
    let config = GrantConfig {
        ships: ShipSelection {
            mode: ShipMode::Groups,
            groups,
            ..ShipSelection::default()
        },
        skins: SkinSelection {
            mode: SkinMode::None,
            ..SkinSelection::default()
        },
        id_offset,
        create_time: ctx.clock.unix_seconds(),
        ..if perfect {
            GrantConfig::default()
        } else {
            GrantConfig {
                level: Maximum::Value(1),
                intimacy: Maximum::Value(crate::ship::grant::NEW_SHIP_INTIMACY),
                oath: false,
                retrofit: Retrofit::None,
                strength: Retrofit::None,
                ..GrantConfig::default()
            }
        }
    };
    let plan = if perfect {
        ship_grant::build_one_or_all(data, &config, exact)
    } else {
        ship_grant::build_base(data, &config, exact)
    }
    .map_err(|_| unavailable(ctx))?;
    if doc.gm_ships().count() + plan.ships.len() > SHIP_LIMIT {
        return Err(unavailable(ctx));
    }
    let mut ships = plan.ships;
    for ship in &mut ships {
        if !perfect {
            ship.max_level = data
                .ship_template(ship.template_id)
                .and_then(|row| row.max_level)
                .unwrap_or(70);
            for skill in &mut ship.skill_id_list {
                skill.skill_lv = 1;
            }
        }
        doc.insert_gm_ship(ship.id, ship.encode_to_vec());
        doc.link_blueprint(data, ship);
    }
    let label = if let [ship] = ships.as_slice() {
        let stats = data
            .ship_statistics(ship.template_id)
            .ok_or_else(|| unavailable(ctx))?;
        format!(
            "{} ({})",
            stats.name,
            data.ship_template(ship.template_id)
                .map_or(0, |row| row.group_type)
        )
    } else {
        ships.len().to_string()
    };
    let mut reply = response(0, format!("{}: {label}", granted(ctx)));
    for chunk in ships.chunks(40) {
        reply = reply.with_push(
            12042,
            &Sc12042 {
                ship_list: chunk.to_vec(),
            },
        );
    }
    Ok(reply)
}

fn grant_skins(
    ctx: &Ctx<'_>,
    doc: &mut PlayerDocument,
    id: Option<u32>,
) -> Result<Reply<Sc11101>, &'static str> {
    let data = game_data(ctx)?;
    let snapshot = ctx.snapshot.ok_or_else(|| unavailable(ctx))?;
    let roster = Roster::new(snapshot, ctx.grant, doc);
    let owned_ids = roster
        .owned_skin_ids(ctx.clock.unix_seconds())
        .ok_or_else(|| unavailable(ctx))?;
    let grantable = |skin: &crate::player::gamedata::SkinTemplate| {
        matches!(skin.skin_type, Some(0 | 1 | 4 | 5))
    };
    let skins = if let Some(id) = id {
        let skin = data
            .skin(id)
            .filter(|skin| grantable(skin))
            .ok_or_else(|| invalid(ctx))?;
        if owned_ids.contains(&id) {
            return Err(owned(ctx));
        }
        vec![skin]
    } else {
        data.skins()
            .into_iter()
            .filter(|skin| grantable(skin) && !owned_ids.contains(&skin.id))
            .collect()
    };
    if skins.is_empty() {
        return Ok(response(0, owned(ctx)));
    }
    let gm = doc.gm.get_or_insert_with(GmProgress::default);
    if gm.skins.len() + skins.len() > SKIN_LIMIT {
        return Err(unavailable(ctx));
    }
    let mut message = snapshot
        .payload(12201)
        .and_then(|payload| Sc12201::decode(payload).ok())
        .ok_or_else(|| unavailable(ctx))?;
    message.skin_list = skins
        .iter()
        .map(|skin| Idtimeinfo {
            id: skin.id,
            time: 0,
        })
        .collect();
    gm.skins.extend(skins.iter().map(|skin| skin.id));
    let label = if let [skin] = skins.as_slice() {
        format!("{} ({})", skin.name, skin.id)
    } else {
        skins.len().to_string()
    };
    Ok(response(0, format!("{}: {label}", granted(ctx))).with_push(12201, &message))
}

fn set_level(
    ctx: &Ctx<'_>,
    commander: Commander,
    doc: &mut PlayerDocument,
    level: u32,
) -> Result<Reply<Sc11101>, &'static str> {
    let data = game_data(ctx)?;
    if data.resource_limit(level, 1).is_none() {
        return Err(invalid(ctx));
    }
    let snapshot = ctx.snapshot.ok_or_else(|| unavailable(ctx))?;
    let old_slots = snapshot
        .payload(13002)
        .and_then(|payload| crate::operations::commission_run::projected_events(payload, doc))
        .and_then(|bytes| crate::proto::Sc13002::decode(bytes.as_slice()).ok())
        .map(|state| state.max_team);
    doc.set_commander_level(level);
    let now = ctx.clock.unix_seconds();
    let commission_update = crate::operations::commission_run::refresh(snapshot, data, doc, now)
        .filter(|state| Some(state.max_team) != old_slots);
    let bytes = projection::project_with_data(
        snapshot,
        commander.0,
        &Frame {
            marker: 0,
            packet_id: 11001,
            packet_index: 0,
            payload: vec![8, 1],
        },
        doc,
        now,
        ctx.grant,
        &crate::player::rename::RenameRules::from_gamedata(ctx.gamedata),
        ctx.gamedata,
    )
    .ok_or_else(|| unavailable(ctx))?;
    let mut frames = bytes.as_slice();
    while let Ok(Some(frame)) = read_frame(&mut frames) {
        if frame.packet_id == 11003 {
            let reply = with_payload(
                response(
                    0,
                    format!(
                        "{}: {level}",
                        localized(
                            ctx,
                            [
                                "指揮官レベル",
                                "Commander level",
                                "指挥官等级",
                                "指揮官等級",
                                "지휘관 레벨"
                            ]
                        )
                    ),
                ),
                11003,
                frame.payload,
            );
            return Ok(if let Some(update) = commission_update {
                reply.with_push(13002, &update)
            } else {
                reply
            });
        }
    }
    Err(unavailable(ctx))
}

fn with_payload(mut reply: Reply<Sc11101>, packet_id: u16, payload: Vec<u8>) -> Reply<Sc11101> {
    reply.pushes.push(Push { packet_id, payload });
    reply
}

pub(crate) fn project_level(payload: &[u8], level: u32, exp: u32) -> Option<Vec<u8>> {
    let mut message = WireMessage::parse(payload)?;
    message.set_varint(3, u64::from(level));
    message.set_varint(4, u64::from(exp));
    Some(message.encode())
}

pub(crate) fn project_skins(payload: &[u8], ids: &BTreeSet<u32>) -> Option<Vec<u8>> {
    let mut message = Sc12201::decode(payload).ok()?;
    message.skin_list.retain(|skin| !ids.contains(&skin.id));
    message
        .skin_list
        .extend(ids.iter().map(|&id| Idtimeinfo { id, time: 0 }));
    Some(message.encode_to_vec())
}

pub(crate) fn ship_frames(doc: &PlayerDocument, roster: &Roster<'_>) -> Option<Vec<Frame>> {
    let ships = doc
        .gm_ships()
        .filter(|(id, _)| roster.owned_ids().contains(id))
        .map(|(_, bytes)| Shipinfo::decode(bytes.as_slice()).ok())
        .collect::<Option<Vec<_>>>()?;
    Some(
        ships
            .chunks(40)
            .map(|chunk| Frame {
                marker: 0,
                packet_id: 12010,
                packet_index: 0,
                payload: Sc12010 {
                    ship_list: chunk.to_vec(),
                }
                .encode_to_vec(),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        login::{Region, new_account},
        network::router::FixedClock,
        network::session::Session,
    };

    #[test]
    fn gm_resource_push_preserves_other_resource_totals() {
        let now = 1_700_000_000;
        let snapshot = new_account::generate_created_without_data(
            new_account::NewAccount {
                account_id: 1,
                name: "Commander".into(),
                ship_id: 301051,
                now,
            },
            Region::Jp,
        )
        .unwrap();
        let ctx = Ctx {
            snapshot: Some(&snapshot),
            player_state: None,
            grant: None,
            gamedata: None,
            clock: &FixedClock(now),
        };
        let mut doc = PlayerDocument::default();
        let reply = update_inventory(&ctx, &mut doc, DropKind::Resource, 1, 5, false).unwrap();
        let push = &reply.pushes[0];
        assert_eq!(push.packet_id, 11004);
        let counts = Sc11004::decode(push.payload.as_slice())
            .unwrap()
            .resource_list
            .into_iter()
            .map(|resource| (resource.r#type, resource.num))
            .collect::<BTreeMap<_, _>>();
        assert_eq!(counts[&1], 3005);
        assert_eq!(counts[&2], 500);
        assert_eq!(counts[&8], 4000);
    }

    #[test]
    fn gm_ship_is_sent_and_stored_with_five_empty_equipment_slots() {
        let now = 1_700_000_000;
        let snapshot = new_account::generate_created_without_data(
            new_account::NewAccount {
                account_id: 1,
                name: "Commander".into(),
                ship_id: 301051,
                now,
            },
            Region::Jp,
        )
        .unwrap();
        let dir = std::env::temp_dir().join(format!("gm-ship-slots-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, value) in [
            ("gameset", "{}"),
            ("item_data_statistics", "{}"),
            ("skill_data_template", "{}"),
            ("ship_skin_template", "{}"),
            (
                "ship_data_statistics",
                r#"{"805041":{"name":"Normandie","nationality":8}}"#,
            ),
            (
                "ship_data_template",
                r#"{"805041":{"group_type":80504,"star":1,"energy":150,"strengthen_id":1}}"#,
            ),
            ("ship_data_group", r#"{"80504":{"group_type":80504}}"#),
            (
                "ship_data_strengthen",
                r#"{"1":{"durability":[0,0,0,0,0],"level_exp":[0,0,0,0,0]}}"#,
            ),
            ("ship_level", r#"{"125":{"level":125}}"#),
            ("intimacy_template", r#"{"7":{"upper_bound":20000}}"#),
        ] {
            std::fs::write(dir.join(format!("{name}.json")), value).unwrap();
        }
        let data = GameData::load(&dir).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        let ctx = Ctx {
            snapshot: Some(&snapshot),
            player_state: None,
            grant: None,
            gamedata: Some(&data),
            clock: &FixedClock(now),
        };
        let empty = vec![crate::proto::EquipskinInfo { id: 0, skin_id: 0 }; 5];
        for perfect in [false, true] {
            let mut doc = PlayerDocument::default();
            let reply = grant_ships(&ctx, &mut doc, Some(805041), perfect).unwrap();
            assert_eq!(reply.pushes[0].packet_id, 12042);
            let sent = Sc12042::decode(reply.pushes[0].payload.as_slice())
                .unwrap()
                .ship_list;
            assert_eq!(sent.len(), 1);
            assert_eq!(sent[0].template_id, 805041);
            assert_eq!(sent[0].equip_info_list, empty);
            let (_, bytes) = doc.gm_ships().next().unwrap();
            let stored = Shipinfo::decode(bytes.as_slice()).unwrap();
            assert_eq!(stored.equip_info_list, empty);
        }
    }

    #[test]
    fn gm_help_replies_and_pushes_world_chat_only_when_enabled() {
        let now = 1_700_000_000;
        let snapshot = new_account::generate_created_without_data(
            new_account::NewAccount {
                account_id: 1,
                name: "Commander".into(),
                ship_id: 301051,
                now,
            },
            Region::Jp,
        )
        .unwrap();
        let ctx = Ctx {
            snapshot: Some(&snapshot),
            player_state: None,
            grant: None,
            gamedata: None,
            clock: &FixedClock(now),
        };
        let mut session = Session::new("127.0.0.1:1234".parse().unwrap());
        let request = Frame {
            marker: 0,
            packet_id: 11100,
            packet_index: 7,
            payload: Cs11100 {
                cmd: "help".into(),
                ..Cs11100::default()
            }
            .encode_to_vec(),
        };
        let enabled = crate::network::routes::router_with_gm(true);
        let unauthorized = enabled.dispatch_all(&ctx, &session, &request).unwrap();
        assert_eq!(unauthorized.len(), 1);
        assert_ne!(
            Sc11101::decode(unauthorized[0].payload.as_slice())
                .unwrap()
                .result,
            0
        );
        session.authenticated = Some(1);
        let disabled = crate::network::routes::router_with_gm(false)
            .dispatch_all(&ctx, &session, &request)
            .unwrap();
        assert_eq!(disabled.len(), 1);
        let old_response = Sc11101::decode(disabled[0].payload.as_slice()).unwrap();
        assert_eq!(old_response.result, 1);
        assert_eq!(
            old_response.msg.as_deref(),
            Some("CMD:help Result:unknown command")
        );
        let frames = enabled.dispatch_all(&ctx, &session, &request).unwrap();
        assert_eq!(
            frames
                .iter()
                .map(|frame| (frame.packet_id, frame.packet_index))
                .collect::<Vec<_>>(),
            std::iter::once((11101, 7))
                .chain(HELP.lines().map(|_| (50101, 0)))
                .collect::<Vec<_>>(),
        );
        let response = Sc11101::decode(frames[0].payload.as_slice()).unwrap();
        let chat = Sc50101::decode(frames[1].payload.as_slice()).unwrap();
        assert_eq!(response.result, 0);
        assert_eq!(response.msg.as_deref(), Some(HELP));
        assert_eq!(
            chat.content,
            format!("[GM] {}", HELP.lines().next().unwrap())
        );
    }
}
