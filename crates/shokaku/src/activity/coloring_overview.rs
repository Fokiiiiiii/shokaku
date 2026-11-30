use crate::{
    network::router::{Commander, Ctx},
    packet::Packet,
    proto::*,
};

pub struct Coloring;
impl Packet for Coloring {
    const REQUEST: u16 = 26008;
    const RESPONSE: u16 = 26001;
    type Request = Cs26008;
    type Response = Sc26001;
}

pub fn coloring(ctx: &Ctx<'_>, commander: Commander, request: Cs26008) -> Option<Sc26001> {
    let data = ctx.gamedata;
    let pictures = data
        .and_then(|data| super::coloring_award::pictures(data, request.act_id))
        .map(|pictures| pictures.map(|(id, _)| id).collect::<Vec<_>>())
        .unwrap_or_default();
    let now = ctx.clock.unix_seconds();
    let (id, cell_list, award_list, start_time) =
        ctx.player_state?.read(Some(commander.0), |doc| {
            let awards = super::coloring_packets::awarded(doc, request.act_id);
            let id = pictures
                .iter()
                .find(|&&id| !awards.iter().any(|award| award.id == id))
                .or_else(|| pictures.last())
                .copied()
                .unwrap_or_default();
            let cells = super::coloring_packets::current_cells(doc, request.act_id, id);
            let start = data
                .and_then(|data| data.activity_template(request.act_id))
                .and_then(|template| super::operations::activity_start(template, &doc.region))
                .unwrap_or(now);
            (id, cells, awards, start)
        })?;
    Some(Sc26001 {
        id,
        cell_list,
        color_list: Vec::new(),
        award_list,
        start_time,
    })
}
