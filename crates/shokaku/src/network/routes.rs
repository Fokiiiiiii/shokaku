use super::router::Router;

macro_rules! packet {
    ($name:ident, $request:ty, $response:ty, $id:expr) => {
        pub struct $name;
        impl Packet for $name {
            const REQUEST: u16 = $id;
            const RESPONSE: u16 = $id + 1;
            type Request = $request;
            type Response = $response;
        }
    };
}

pub(crate) use packet;

pub fn router() -> Router {
    router_with_gm(true)
}

pub fn router_with_gm(gm_enabled: bool) -> Router {
    let router = Router::new();
    let router = crate::activity::routes::register(router);
    let router = crate::fleet::routes::register(router);
    let router = crate::network::registration::register(router);
    let router = crate::mail::routes::register(router);
    let router = crate::social::routes::register(router, gm_enabled);
    let router = crate::gm::routes::register(router, gm_enabled);
    let router = crate::chapter::routes::register(router);
    let router = crate::ship::routes::register(router);
    let router = crate::operations::routes::register(router);
    let router = crate::login::routes::register(router);
    let router = crate::player::routes::register(router);
    let router = crate::inventory::routes::register(router);
    let router = crate::equipment::routes::register(router);
    let router = crate::dorm3d::routes::register(router);
    let router = crate::shop::routes::register(router);
    let router = crate::guild::routes::register(router);
    let router = crate::backyard::routes::register(router);
    let router = crate::island::routes::register(router);
    let router = crate::meowfficer::routes::register(router);
    let router = crate::minigame::routes::register(router);
    let router = crate::educate::routes::register(router);
    crate::world::routes::register(router, gm_enabled)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    fn request_ids(dir: &Path, ids: &mut Vec<u16>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                request_ids(&path, ids);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let source = std::fs::read_to_string(&path).unwrap();
                let source = source.split("#[cfg(test)]").next().unwrap();
                ids.extend(
                    source
                        .split("const REQUEST: u16 = ")
                        .skip(1)
                        .filter_map(|rest| {
                            rest.split(';').next()?.replace('_', "").parse::<u16>().ok()
                        }),
                );
            }
        }
    }

    #[test]
    fn every_declared_request_is_registered() {
        let router = crate::operations::exercise_npc::router(super::router());
        let mut ids = Vec::new();
        request_ids(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut ids);
        assert!(ids.len() > 300, "found only {} requests", ids.len());
        ids.retain(|id| !router.has_handler(*id));
        assert!(ids.is_empty(), "requests without a handler: {ids:?}");
    }
}
