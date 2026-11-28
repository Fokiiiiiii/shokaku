use crate::network::router::{Commander, Ctx, Router};
use crate::network::routes::packet;
use crate::player::store::StoreError;
use crate::{packet::Packet, proto::*};
use prost::Message;

packet!(RankPage, Cs18201, Sc18202, 18201);
packet!(RankSelf, Cs18203, Sc18204, 18203);
packet!(Rename, Cs11007, Sc11008, 11007);
packet!(Manifesto, Cs11009, Sc11010, 11009);
packet!(Secretaries, Cs11011, Sc11012, 11011);
packet!(HarvestResource, Cs11013, Sc11014, 11013);
packet!(StoryRead, Cs11017, Sc11018, 11017);
packet!(StoryList, Cs11032, Sc11033, 11032);

pub(crate) fn register(router: Router) -> Router {
    router
        .authed::<crate::player::cheater_mark::Mark, _>(crate::player::cheater_mark::route)
        .authed::<crate::player::attire_packets::Apply, _>(crate::player::attire_packets::route)
        .authed_silent::<crate::player::tutorial::Guide, _>(crate::player::tutorial::guide)
        .authed::<crate::player::tutorial::Story, _>(crate::player::tutorial::story)
        .authed::<crate::player::tutorial::Stories, _>(crate::player::tutorial::stories)
        .authed_silent::<crate::player::appreciation_version::Version, _>(
            crate::player::appreciation_version::route,
        )
        .authed::<Manifesto, _>(crate::player::profile_routes::manifesto)
        .authed::<Secretaries, _>(crate::player::profile_routes::secretaries)
        .authed_with_pushes::<HarvestResource, _>(crate::player::harvest::route)
        .authed::<crate::player::profile::CommonFlag, _>(crate::player::profile::common_flag)
        .authed::<crate::player::common_flag_cancel::CancelCommonFlag, _>(
            crate::player::common_flag_cancel::route,
        )
        .authed::<crate::player::profile::LivingAreaCover, _>(
            crate::player::profile::livingarea_cover,
        )
        .authed::<crate::player::profile::LoadingPicsPacket, _>(
            crate::player::profile::loading_pics,
        )
        .authed::<RankPage, _>(crate::player::power_rank::page)
        .authed::<crate::player::power_rank::SelfRank, _>(crate::player::power_rank::self_rank)
        .authed::<crate::player::appreciation::GalleryUnlock, _>(
            crate::player::appreciation::gallery_unlock,
        )
        .authed::<crate::player::appreciation::MusicUnlock, _>(
            crate::player::appreciation::music_unlock,
        )
        .authed::<crate::player::appreciation::GalleryLike, _>(
            crate::player::appreciation::gallery_like,
        )
        .authed::<crate::player::appreciation::MusicLike, _>(
            crate::player::appreciation::music_like,
        )
        .authed::<crate::player::appreciation::MusicSettings, _>(
            crate::player::appreciation::music_settings,
        )
        .authed::<Rename, _>(rename)
        .authed::<crate::player::assist::Request, _>(crate::player::assist::route)
}

fn rename(ctx: &Ctx<'_>, c: Commander, req: Cs11007) -> Option<Sc11008> {
    use crate::player::rename::{RenameError, RenameFacts, RenameRules, evaluate_with_rules};
    let snapshot = ctx.snapshot?;
    let profile = snapshot.authenticated_profile(c.0)?;
    let login = Sc11003::decode(snapshot.payload(11003)?).ok()?;
    let snapshot_deadline = login
        .cd_list
        .iter()
        .find(|cd| cd.key == 1)
        .map(|cd| cd.timestamp)
        .unwrap_or(0);
    let forced_snapshot = login.flag_list.contains(&1_000_010);
    let inventory = crate::inventory::ledger::Inventory::from_login(
        snapshot.payload(11003)?,
        snapshot.payload(15001)?,
    )?;
    let rules = RenameRules::from_gamedata(ctx.gamedata);
    let result = ctx.player_state?.write(Some(c.0), |doc| {
        let commander = doc.commander.clone().unwrap_or_default();
        let ledger = doc.inventory.clone().unwrap_or_default();
        let facts = RenameFacts {
            current_name: commander.name.as_deref().unwrap_or(&login.name),
            last_renamed_at: commander.renamed_at,
            level: profile.level,
            inventory: &inventory,
            ledger: &ledger,
        };
        let plan = if req.r#type == 2 {
            if !commander.forced_rename_pending.unwrap_or(forced_snapshot)
                || !crate::player::rename::valid_name(&req.name)
                || req.name == facts.current_name
            {
                return Err(RenameError::UnsupportedType);
            }
            crate::player::rename::RenamePlan {
                new_name: req.name.clone(),
                new_ledger: ledger,
                renamed_at: commander.renamed_at,
            }
        } else {
            if req.r#type == 1
                && commander.renamed_at == 0
                && crate::player::rename::snapshot_cooldown_active(
                    snapshot_deadline,
                    ctx.clock.unix_seconds(),
                )
            {
                return Err(RenameError::Cooldown);
            }
            evaluate_with_rules(
                &facts,
                req.r#type,
                &req.name,
                ctx.clock.unix_seconds(),
                &rules,
            )?
        };
        doc.commander = Some(crate::player::document::Commander {
            name: Some(plan.new_name),
            renamed_at: plan.renamed_at,
            forced_rename_pending: if req.r#type == 2 {
                Some(false)
            } else {
                commander.forced_rename_pending
            },
            flagship_skin_id: commander.flagship_skin_id,
        });
        doc.inventory = Some(plan.new_ledger);
        Ok::<_, RenameError>(())
    })?;
    Some(Sc11008 {
        result: match result {
            Ok(()) => 0,
            Err(StoreError::Rejected(e)) => e.into(),
            Err(StoreError::Persist(_)) => RenameError::PersistFailed.into(),
        },
    })
}
