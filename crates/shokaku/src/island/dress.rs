use crate::island::config::IslandConfig;
use crate::proto::*;
use prost::Message;

pub struct ShipDress;
pub struct SkinColor;
pub struct CommanderDress;
pub struct DressColor;
macro_rules! packet {
    ($name:ident, $req:ty, $res:ty, $id:expr) => {
        impl crate::packet::Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $req;
            type Response = $res;
        }
    };
}
packet!(ShipDress, Cs21617, Sc21618, 21617);
packet!(SkinColor, Cs21619, Sc21620, 21619);
packet!(CommanderDress, Cs21626, Sc21627, 21626);
packet!(DressColor, Cs21628, Sc21629, 21628);

fn update<T>(
    ctx: &crate::network::router::Ctx<'_>,
    commander: u32,
    action: impl FnOnce(&mut Sc21201, &IslandConfig) -> Option<T>,
) -> Option<T> {
    let config = &ctx.gamedata?.island;
    ctx.player_state?
        .write(Some(commander), |doc| {
            let mut snapshot = match &doc.island {
                Some(saved) => Sc21201::decode(saved.snapshot.as_slice()).map_err(|_| ())?,
                None => crate::island::snapshot::initial(commander, ctx.gamedata),
            };
            let result = action(&mut snapshot, config).ok_or(())?;
            let saved = crate::island::snapshot::IslandState {
                snapshot: snapshot.encode_to_vec(),
            };
            if !saved.valid(commander) {
                return Err(());
            }
            doc.island = Some(saved);
            Ok(result)
        })?
        .ok()
}
fn take(s: &mut Sc21201, costs: &[[u32; 2]]) -> Option<()> {
    let items = &mut s.island.private_data.as_mut()?.item_list;
    for [id, count] in costs {
        let item = items.iter_mut().find(|item| item.id == *id)?;
        item.num = item.num.checked_sub(*count)?;
    }
    Some(())
}
fn ship_skin(s: &mut Sc21201, ship: u32, skin: u32) -> Option<&mut PbIslandSkin> {
    s.island
        .public_data
        .ship_sys
        .skin_list
        .iter_mut()
        .find(|v| v.ship_id == ship)?
        .skin_list
        .iter_mut()
        .find(|v| v.id == skin)
}
fn change_ship(s: &mut Sc21201, c: &IslandConfig, r: &Cs21617, now: u32) -> Option<()> {
    let sys = &s.island.public_data.ship_sys;
    if r.ship_id != 1 && !sys.ship_list.iter().any(|v| v.id == r.ship_id) {
        return None;
    }
    if r.skin_id != 0 {
        let skin = ship_skin(s, r.ship_id, r.skin_id)?;
        if r.color_id != 0 && !skin.color_list.contains(&r.color_id) {
            return None;
        }
        skin.color_id = r.color_id;
    } else if r.color_id != 0 {
        return None;
    }
    let sys = &mut s.island.public_data.ship_sys;
    for id in &r.unload_dress {
        let pos = sys
            .wear_list
            .iter()
            .position(|v| v.ship_id == r.ship_id && v.dress_id == *id)?;
        sys.wear_list.remove(pos);
        if let Some(stock) = sys.had_dress.iter_mut().find(|v| v.id == *id) {
            stock.num += 1;
        } else {
            sys.had_dress.push(PbIslandDressNum {
                id: *id,
                num: 1,
                read: 1,
                time: now,
            });
        }
    }
    for wear in &r.dress_list {
        if c.dresses.get(&wear.dress_id)?.belongto != 2 {
            return None;
        }
        if wear.ship_id == 0 {
            let stock = sys.had_dress.iter_mut().find(|v| v.id == wear.dress_id)?;
            stock.num = stock.num.checked_sub(1)?;
        } else {
            let pos = sys
                .wear_list
                .iter()
                .position(|v| v.ship_id == wear.ship_id && v.dress_id == wear.dress_id)?;
            sys.wear_list.remove(pos);
        }
        sys.wear_list.push(PbIslandShipWear {
            ship_id: r.ship_id,
            dress_id: wear.dress_id,
        });
    }
    if let Some(ship) = sys.ship_list.iter_mut().find(|v| v.id == r.ship_id) {
        ship.cur_skin_id = r.skin_id;
    }
    Some(())
}
fn buy_skin(s: &mut Sc21201, c: &IslandConfig, r: &Cs21619) -> Option<()> {
    let color = c.skin_colors.get(&r.color_id)?;
    if ship_skin(s, r.ship_id, color.skin_group)?
        .color_list
        .contains(&r.color_id)
    {
        return None;
    }
    take(s, &color.cost)?;
    ship_skin(s, r.ship_id, color.skin_group)?
        .color_list
        .push(r.color_id);
    Some(())
}
fn buy_dress(s: &mut Sc21201, c: &IslandConfig, r: &Cs21628) -> Option<()> {
    if r.id != 0 {
        return None;
    }
    let color = c.dress_colors.get(&r.color_id)?;
    let owned = s
        .island
        .private_data
        .as_ref()?
        .user_dress
        .had_dress
        .iter()
        .find(|v| v.id == color.belongto_dress)?;
    if owned.color_list.contains(&r.color_id) {
        return None;
    }
    take(s, &color.cost)?;
    s.island
        .private_data
        .as_mut()?
        .user_dress
        .had_dress
        .iter_mut()
        .find(|v| v.id == color.belongto_dress)?
        .color_list
        .push(r.color_id);
    Some(())
}
fn change_commander(
    s: &mut Sc21201,
    c: &IslandConfig,
    r: &Cs21626,
    commander: u32,
) -> Option<Vec<PbCapState>> {
    if r.island_id != commander {
        return None;
    }
    let d = &mut s.island.private_data.as_mut()?.user_dress;
    for entry in &r.dress_list {
        if entry.id == 0 {
            if matches!(entry.r#type, 4..=6) {
                return None;
            }
            continue;
        }
        let config = c.dresses.get(&entry.id)?;
        if config.belongto != 1
            || config.r#type != entry.r#type
            || !d.had_dress.iter().any(|v| {
                v.id == entry.id || config.related_dress != 0 && v.id == config.related_dress
            })
        {
            return None;
        }
    }
    for color in &r.color_list {
        let owned = d.had_dress.iter_mut().find(|v| v.id == color.id)?;
        if color.color != 0 && !owned.color_list.contains(&color.color) {
            return None;
        }
        owned.color = color.color;
    }
    let hat = r.dress_list.iter().find(|v| v.r#type == 7).map(|v| v.id);
    let mut caps = Vec::new();
    for entry in &r.dress_list {
        if let Some(cur) = d.cur_dress.iter_mut().find(|v| v.r#type == entry.r#type) {
            cur.id = entry.id;
        } else {
            d.cur_dress.push(entry.clone());
        }
        if entry.r#type != 6 || entry.id == 0 {
            continue;
        }
        let twin = c.dresses.get(&entry.id)?.cloth_related;
        if twin != 0 {
            d.twin_cur_list.retain(|id| *id != twin && *id != entry.id);
            d.twin_cur_list.push(entry.id);
        }
        if let Some(hat) = hat
            && c.dresses.values().any(|v| v.related_dress == entry.id)
        {
            let cap = PbCapState {
                dress_id: entry.id,
                cap_id: if c
                    .dresses
                    .get(&hat)
                    .is_some_and(|v| v.related_dress == entry.id)
                {
                    hat
                } else {
                    0
                },
            };
            d.cap_list.retain(|v| v.dress_id != entry.id);
            d.cap_list.push(cap.clone());
            caps.push(cap);
        }
    }
    Some(caps)
}
pub fn ship_dress(
    ctx: &crate::network::router::Ctx<'_>,
    cmd: crate::network::router::Commander,
    req: Cs21617,
) -> Option<Sc21618> {
    Some(Sc21618 {
        result: u32::from(
            update(ctx, cmd.0, |s, c| {
                change_ship(s, c, &req, ctx.clock.unix_seconds())
            })
            .is_none(),
        ),
    })
}
pub fn skin_color(
    ctx: &crate::network::router::Ctx<'_>,
    cmd: crate::network::router::Commander,
    req: Cs21619,
) -> Option<Sc21620> {
    Some(Sc21620 {
        result: u32::from(update(ctx, cmd.0, |s, c| buy_skin(s, c, &req)).is_none()),
    })
}
pub fn commander_dress(
    ctx: &crate::network::router::Ctx<'_>,
    cmd: crate::network::router::Commander,
    req: Cs21626,
) -> Option<Sc21627> {
    let caps = update(ctx, cmd.0, |s, c| change_commander(s, c, &req, cmd.0));
    Some(Sc21627 {
        result: u32::from(caps.is_none()),
        cap_list: caps.unwrap_or_default(),
    })
}
pub fn dress_color(
    ctx: &crate::network::router::Ctx<'_>,
    cmd: crate::network::router::Commander,
    req: Cs21628,
) -> Option<Sc21629> {
    Some(Sc21629 {
        result: u32::from(update(ctx, cmd.0, |s, c| buy_dress(s, c, &req)).is_none()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn island_dress_purchase_and_equip() {
        let dir = std::env::temp_dir().join(format!("island-dress-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("island_dress_template.json"), r#"{"10":{"belongto":2,"type":1,"related_dress":0},"20":{"belongto":1,"type":6,"related_dress":0},"21":{"belongto":1,"type":7,"related_dress":20}}"#).unwrap();
        std::fs::write(
            dir.join("island_dress_colordiff_template.json"),
            r#"{"30":{"belongto_dress":20,"cost":[[3,1]]}}"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("island_skin_colordiff_template.json"),
            r#"{"40":{"skin_group":50,"cost":[[3,1]]}}"#,
        )
        .unwrap();
        let c = IslandConfig::load(&dir).unwrap();
        let mut s = crate::island::snapshot::initial(99, None);
        let sys = &mut s.island.public_data.ship_sys;
        sys.ship_list.push(PbIslandShip {
            id: 2,
            ..Default::default()
        });
        sys.had_dress.push(PbIslandDressNum {
            id: 10,
            num: 1,
            read: 1,
            time: 0,
        });
        sys.skin_list.push(PbIslandShipSkin {
            ship_id: 2,
            skin_list: vec![PbIslandSkin {
                id: 50,
                color_id: 0,
                color_list: vec![],
            }],
        });
        let private = s.island.private_data.as_mut().unwrap();
        private.item_list.push(PbIslandItem { id: 3, num: 2 });
        private.user_dress.had_dress.push(PbIslandDressUser {
            id: 20,
            state: 1,
            color: 0,
            color_list: vec![],
        });
        buy_skin(
            &mut s,
            &c,
            &Cs21619 {
                ship_id: 2,
                color_id: 40,
            },
        )
        .unwrap();
        change_ship(
            &mut s,
            &c,
            &Cs21617 {
                ship_id: 2,
                unload_dress: vec![],
                dress_list: vec![PbIslandShipWear {
                    ship_id: 0,
                    dress_id: 10,
                }],
                skin_id: 50,
                color_id: 40,
            },
            10,
        )
        .unwrap();
        buy_dress(
            &mut s,
            &c,
            &Cs21628 {
                id: 0,
                color_id: 30,
            },
        )
        .unwrap();
        let caps = change_commander(
            &mut s,
            &c,
            &Cs21626 {
                island_id: 99,
                dress_list: vec![
                    PbIslandCurDress { r#type: 6, id: 20 },
                    PbIslandCurDress { r#type: 7, id: 21 },
                ],
                color_list: vec![PbDressColor { id: 20, color: 30 }],
            },
            99,
        )
        .unwrap();
        let restored = Sc21201::decode(s.encode_to_vec().as_slice()).unwrap();
        assert_eq!(
            restored.island.public_data.ship_sys.wear_list[0].dress_id,
            10
        );
        assert_eq!(
            restored.island.public_data.ship_sys.skin_list[0].skin_list[0].color_id,
            40
        );
        let private = restored.island.private_data.unwrap();
        assert_eq!(private.item_list.iter().find(|v| v.id == 3).unwrap().num, 0);
        assert_eq!(private.user_dress.had_dress[0].color, 30);
        assert_eq!(caps[0].cap_id, 21);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
