use crate::{
    network::router::{Commander, Ctx},
    packet::{Packet, Required},
};

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChargeListRequest {
    #[prost(uint32, optional, tag = "1")]
    pub r#type: Option<u32>,
}

impl Required for ChargeListRequest {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShopInfo {
    #[prost(uint32, optional, tag = "1")]
    pub shop_id: Option<u32>,
    #[prost(uint32, optional, tag = "2")]
    pub pay_count: Option<u32>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChargeListResponse {
    #[prost(uint32, repeated, packed = "false", tag = "1")]
    pub first_pay_list: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub pay_list: Vec<ShopInfo>,
    #[prost(message, repeated, tag = "3")]
    pub normal_list: Vec<ShopInfo>,
    #[prost(message, repeated, tag = "4")]
    pub normal_group_list: Vec<ShopInfo>,
}

pub struct ChargeList;

impl Packet for ChargeList {
    const REQUEST: u16 = 16104;
    const RESPONSE: u16 = 16105;
    type Request = ChargeListRequest;
    type Response = ChargeListResponse;
}

fn response(req: ChargeListRequest) -> Option<ChargeListResponse> {
    if req.r#type != Some(0) {
        return None;
    }
    Some(ChargeListResponse {
        first_pay_list: Vec::new(),
        pay_list: Vec::new(),
        normal_list: Vec::new(),
        normal_group_list: Vec::new(),
    })
}

pub fn route(
    ctx: &Ctx<'_>,
    commander: Commander,
    req: ChargeListRequest,
) -> Option<ChargeListResponse> {
    let mut reply = response(req)?;
    if let Some(data) = ctx.gamedata {
        reply.normal_list = configured_packages(data.shop_templates());
        if let Some((shop, region)) = ctx
            .player_state
            .and_then(|state| {
                state.read(Some(commander.0), |doc| {
                    (doc.normal_shop.clone(), doc.region.clone())
                })
            })
            .and_then(|(shop, region)| Some((shop?, region)))
        {
            let now = ctx.clock.unix_seconds();
            let period = |row: &serde_json::Value| {
                super::normal::period(
                    row["group_type"].as_u64().unwrap_or_default() as u32,
                    &region,
                    now,
                )
            };
            for entry in &mut reply.normal_list {
                if let Some(id) = entry.shop_id
                    && let Some(row) = data.shop_template(id)
                {
                    entry.pay_count = Some(super::normal::count(&shop.purchases, id, period(row)));
                }
            }
            let groups: std::collections::BTreeMap<_, _> = data
                .shop_templates()
                .filter_map(|(_, row)| {
                    let id = row["group"].as_u64()? as u32;
                    let count = super::normal::count(&shop.groups, id, period(row));
                    (id != 0 && count != 0).then_some((id, count))
                })
                .collect();
            reply.normal_group_list = groups
                .into_iter()
                .map(|(id, count)| ShopInfo {
                    shop_id: Some(id),
                    pay_count: Some(count),
                })
                .collect();
        }
    }
    if crate::shop::charge::free_charge_enabled()
        && let Some((mut charge, day)) = ctx.player_state.and_then(|state| {
            state
                .read(Some(commander.0), |doc| {
                    Some((
                        doc.charge_state.clone()?,
                        crate::shop::charge::server_day(&doc.region, ctx.clock.unix_seconds()),
                    ))
                })
                .flatten()
        })
    {
        reply.first_pay_list = charge.doubled.into_iter().collect();
        if charge.daily_purchase_day == Some(day) {
            charge.purchases.extend(charge.daily_purchases);
        }
        reply.pay_list = charge
            .purchases
            .into_iter()
            .map(|(id, count)| ShopInfo {
                shop_id: Some(id),
                pay_count: Some(count),
            })
            .collect();
    }
    Some(reply)
}

fn configured_packages<'a>(
    rows: impl Iterator<Item = (&'a u32, &'a serde_json::Value)>,
) -> Vec<ShopInfo> {
    let mut packages: Vec<_> = rows
        .filter_map(|(id, row)| {
            matches!(
                row.get("genre").and_then(|value| value.as_str()),
                Some(
                    "gift_package"
                        | "gift_package_act"
                        | "new_server_shop"
                        | "cruise_skin"
                        | "cruise_gearskin"
                )
            )
            .then_some(ShopInfo {
                shop_id: Some(*id),
                pay_count: Some(0),
            })
        })
        .collect();
    packages.sort_by_key(|entry| entry.shop_id);
    packages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_packages_populate_new_account_counts() {
        let rows = std::collections::BTreeMap::from([
            (12, serde_json::json!({"genre": "gift_package"})),
            (13, serde_json::json!({"genre": "new_server_shop"})),
            (14, serde_json::json!({"genre": "shopping_street"})),
        ]);
        assert_eq!(
            configured_packages(rows.iter()),
            vec![
                ShopInfo {
                    shop_id: Some(12),
                    pay_count: Some(0)
                },
                ShopInfo {
                    shop_id: Some(13),
                    pay_count: Some(0)
                }
            ]
        );
    }

    #[test]
    fn charge_list_reports_no_purchase_history_for_new_accounts() {
        assert_eq!(
            response(ChargeListRequest { r#type: Some(0) }),
            Some(ChargeListResponse {
                first_pay_list: Vec::new(),
                pay_list: Vec::new(),
                normal_list: Vec::new(),
                normal_group_list: Vec::new(),
            })
        );
    }

    #[test]
    fn charge_list_rejects_unknown_types() {
        assert!(response(ChargeListRequest { r#type: Some(1) }).is_none());
    }
}
