use crate::network::router::Router;

pub(crate) fn register(router: Router) -> Router {
    router
        .public::<crate::network::tracking_packets::PackageIndex, _>(
            crate::network::tracking_packets::package_index,
        )
        .authed_silent::<crate::network::tracking_packets::Tracking, _>(
            crate::network::tracking_packets::tracking,
        )
        .authed_silent::<crate::network::tracking_packets::NewTracking, _>(
            crate::network::tracking_packets::new_tracking,
        )
        .authed_silent::<crate::activity::event_packet_data::MainSceneTracking, _>(
            crate::activity::event_packet_data::main_scene_tracking,
        )
        .authed_silent::<crate::network::tracking_packets::Track, _>(
            crate::network::tracking_packets::track,
        )
        .authed::<crate::network::legacy_packets::ProtocolTest, _>(
            crate::network::legacy_packets::protocol_test,
        )
}
