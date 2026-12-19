#[derive(Clone, PartialEq, prost::Message)]
pub struct AchievementInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
    #[prost(uint32, required, tag = "3")]
    pub timestamp: u32,
}

impl crate::packet::Required for AchievementInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Activityinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub stop_time: u32,
    #[prost(uint32, optional, tag = "3")]
    pub data1: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub data2: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    pub data3: Option<u32>,
    #[prost(uint32, optional, tag = "6")]
    pub data4: Option<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub data1_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "8", packed = "false")]
    pub data2_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "9", packed = "false")]
    pub data3_list: Vec<u32>,
    #[prost(message, repeated, tag = "10")]
    pub date1_key_value_list: Vec<Keyvaluelist>,
    #[prost(message, repeated, tag = "11")]
    pub group_list: Vec<Groupinfo>,
    #[prost(message, repeated, tag = "13")]
    pub collection_list: Vec<Collectioninfo>,
    #[prost(message, repeated, tag = "14")]
    pub task_list: Vec<Taskinfo>,
    #[prost(message, repeated, tag = "15")]
    pub buff_list: Vec<Benefitbuff>,
    #[prost(string, optional, tag = "16")]
    pub str_data1: Option<String>,
    #[prost(uint32, repeated, tag = "17", packed = "false")]
    pub data4_list: Vec<u32>,
    #[prost(message, optional, tag = "18")]
    pub mall: Option<PbActivityMall>,
}

impl crate::packet::Required for Activityinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActGoodsBuy {
    #[prost(uint32, required, tag = "1")]
    pub itemid: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for ActGoodsBuy {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActGoodsInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub bought_record: Vec<u32>,
}

impl crate::packet::Required for ActGoodsInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActInfo {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "3")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub time: u32,
}

impl crate::packet::Required for ActInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActTask {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
}

impl crate::packet::Required for ActTask {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActTaskInitList {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub tasks: Vec<ActTask>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub finish_ids: Vec<u32>,
}

impl crate::packet::Required for ActTaskInitList {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActTaskList {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub tasks: Vec<ActTask>,
}

impl crate::packet::Required for ActTaskList {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ActTaskUpdate {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub task_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub mode: u32,
    #[prost(uint32, required, tag = "4")]
    pub progress: u32,
}

impl crate::packet::Required for ActTaskUpdate {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct AiAct {
    #[prost(message, required, tag = "1")]
    pub ai_pos: Chaptercellpos,
    #[prost(uint32, optional, tag = "2")]
    pub strategy_id: Option<u32>,
    #[prost(message, optional, tag = "3")]
    pub target_pos: Option<Chaptercellpos>,
    #[prost(message, repeated, tag = "4")]
    pub move_path: Vec<Chaptercellpos>,
    #[prost(message, repeated, tag = "6")]
    pub ship_update: Vec<Shipinchapter>,
    #[prost(uint32, required, tag = "7")]
    pub r#type: u32,
    #[prost(message, repeated, tag = "8")]
    pub pos_list: Vec<Worldposinfo>,
}

impl crate::packet::Required for AiAct {
    const REQUIRED: &'static [u32] = &[1, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApartmentFurniture {
    #[prost(uint32, required, tag = "1")]
    pub furniture_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub slot_id: u32,
}

impl crate::packet::Required for ApartmentFurniture {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApartmentGift {
    #[prost(uint32, required, tag = "1")]
    pub gift_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub number: u32,
    #[prost(uint32, required, tag = "3")]
    pub used_number: u32,
}

impl crate::packet::Required for ApartmentGift {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApartmentGiftShop {
    #[prost(uint32, required, tag = "1")]
    pub gift_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for ApartmentGiftShop {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApartmentGiveGift {
    #[prost(uint32, required, tag = "1")]
    pub gift_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub number: u32,
}

impl crate::packet::Required for ApartmentGiveGift {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApartmentIns {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
    #[prost(uint32, required, tag = "2")]
    pub care_flag: u32,
    #[prost(uint32, required, tag = "3")]
    pub cur_back: u32,
    #[prost(uint32, required, tag = "4")]
    pub cur_comm_id: u32,
    #[prost(message, repeated, tag = "5")]
    pub comm_list: Vec<CommInfo>,
    #[prost(message, repeated, tag = "6")]
    pub phone_list: Vec<PhoneInfo>,
    #[prost(message, repeated, tag = "7")]
    pub friend_list: Vec<FriendCircleInfo>,
}

impl crate::packet::Required for ApartmentIns {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApartmentRoom {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub furnitures: Vec<ApartmentFurniture>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub collections: Vec<u32>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub ships: Vec<u32>,
}

impl crate::packet::Required for ApartmentRoom {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApartmentShip {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
    #[prost(uint32, required, tag = "2")]
    pub favor_lv: u32,
    #[prost(uint32, required, tag = "3")]
    pub favor_exp: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub regular_trigger: Vec<u32>,
    #[prost(uint32, required, tag = "5")]
    pub daily_favor: u32,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub dialogues: Vec<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub skins: Vec<u32>,
    #[prost(uint32, required, tag = "8")]
    pub cur_skin: u32,
    #[prost(string, required, tag = "9")]
    pub name: String,
    #[prost(uint32, required, tag = "10")]
    pub name_cd: u32,
    #[prost(uint32, required, tag = "11")]
    pub visit_time: u32,
    #[prost(message, repeated, tag = "12")]
    pub hidden_info: Vec<SkinHiddenInfo>,
}

impl crate::packet::Required for ApartmentShip {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5, 8, 9, 10, 11];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ApaEventInfo {
    #[prost(uint32, required, tag = "1")]
    pub event_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
    #[prost(uint32, required, tag = "3")]
    pub ship_id: u32,
}

impl crate::packet::Required for ApaEventInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Appreciationinfo {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub gallerys: Vec<u32>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub musics: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub favor_gallerys: Vec<u32>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub favor_musics: Vec<u32>,
    #[prost(uint32, required, tag = "5")]
    pub music_no: u32,
    #[prost(uint32, required, tag = "6")]
    pub music_mode: u32,
}

impl crate::packet::Required for Appreciationinfo {
    const REQUIRED: &'static [u32] = &[5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Arenashop {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Arenashop {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Awardinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Awardinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Benefitbuff {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub timestamp: u32,
}

impl crate::packet::Required for Benefitbuff {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Bluprintinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub blue_print_level: u32,
    #[prost(uint32, required, tag = "5")]
    pub exp: u32,
    #[prost(uint32, optional, tag = "6")]
    pub start_duration: Option<u32>,
}

impl crate::packet::Required for Bluprintinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Boss4th {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub boss_hp: u32,
    #[prost(uint32, required, tag = "3")]
    pub death: u32,
    #[prost(uint32, required, tag = "4")]
    pub hour_traffic: u32,
    #[prost(uint32, required, tag = "5")]
    pub hour_off: u32,
}

impl crate::packet::Required for Boss4th {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Bosseventfleet {
    #[prost(uint32, required, tag = "1")]
    pub fleet_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub ships: Vec<TeamCell>,
    #[prost(message, repeated, tag = "3")]
    pub commanders: Vec<Commandersinfo>,
}

impl crate::packet::Required for Bosseventfleet {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct BuffInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub stack: u32,
    #[prost(uint32, required, tag = "3")]
    pub timestamp: u32,
    #[prost(uint32, required, tag = "4")]
    pub round: u32,
    #[prost(uint32, required, tag = "5")]
    pub step: u32,
}

impl crate::packet::Required for BuffInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct BuffSlot {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(uint32, required, tag = "2")]
    pub itemid: u32,
    #[prost(uint32, required, tag = "3")]
    pub itemnum: u32,
}

impl crate::packet::Required for BuffSlot {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Buildinfo {
    #[prost(uint32, required, tag = "1")]
    pub time: u32,
    #[prost(uint32, required, tag = "2")]
    pub finish_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub build_id: u32,
}

impl crate::packet::Required for Buildinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct BuildInfo {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(uint32, required, tag = "2")]
    pub tid: u32,
}

impl crate::packet::Required for BuildInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CapitalLog {
    #[prost(uint32, required, tag = "1")]
    pub member_id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub event_type: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub event_target: Vec<u32>,
    #[prost(uint32, required, tag = "5")]
    pub time: u32,
}

impl crate::packet::Required for CapitalLog {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cardinfo {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub left_date: u32,
}

impl crate::packet::Required for Cardinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cellflag {
    #[prost(message, required, tag = "1")]
    pub pos: Chaptercellpos,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub flag_list: Vec<u32>,
}

impl crate::packet::Required for Cellflag {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cellsinfo {
    #[prost(uint32, required, tag = "1")]
    pub row: u32,
    #[prost(uint32, required, tag = "2")]
    pub column: u32,
    #[prost(uint32, required, tag = "3")]
    pub color: u32,
}

impl crate::packet::Required for Cellsinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Challengeinfo {
    #[prost(uint32, required, tag = "1")]
    pub season_max_score: u32,
    #[prost(uint32, required, tag = "2")]
    pub activity_max_score: u32,
    #[prost(uint32, required, tag = "3")]
    pub season_max_level: u32,
    #[prost(uint32, required, tag = "4")]
    pub activity_max_level: u32,
    #[prost(uint32, required, tag = "5")]
    pub season_id: u32,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub dungeon_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub buff_list: Vec<u32>,
}

impl crate::packet::Required for Challengeinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Chapterawardinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub award: u32,
    #[prost(uint32, required, tag = "3")]
    pub flag: u32,
}

impl crate::packet::Required for Chapterawardinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Chaptercellinfo {
    #[prost(message, required, tag = "1")]
    pub pos: Chaptercellpos,
    #[prost(uint32, optional, tag = "2")]
    pub discovered: Option<u32>,
}

impl crate::packet::Required for Chaptercellinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Chaptercellpos {
    #[prost(uint32, required, tag = "1")]
    pub row: u32,
    #[prost(uint32, required, tag = "2")]
    pub column: u32,
}

impl crate::packet::Required for Chaptercellpos {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Chapterinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
    #[prost(uint32, required, tag = "3")]
    pub kill_boss_count: u32,
    #[prost(uint32, required, tag = "4")]
    pub kill_enemy_count: u32,
    #[prost(uint32, required, tag = "5")]
    pub take_box_count: u32,
    #[prost(uint32, required, tag = "6")]
    pub defeat_count: u32,
    #[prost(uint32, required, tag = "7")]
    pub today_defeat_count: u32,
    #[prost(uint32, required, tag = "8")]
    pub pass_count: u32,
}

impl crate::packet::Required for Chapterinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChapterAutoBattle {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(uint32, required, tag = "3")]
    pub time: u32,
    #[prost(uint32, required, tag = "4")]
    pub ticket_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub seconds: u32,
}

impl crate::packet::Required for ChapterAutoBattle {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChapterAutoRecord {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(uint32, required, tag = "3")]
    pub seconds: u32,
}

impl crate::packet::Required for ChapterAutoRecord {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChapterAutoTicket {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(uint32, required, tag = "3")]
    pub num: u32,
}

impl crate::packet::Required for ChapterAutoTicket {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Childinfo {
    #[prost(string, required, tag = "1")]
    pub id: String,
    #[prost(uint32, required, tag = "2")]
    pub x: u32,
    #[prost(uint32, required, tag = "3")]
    pub y: u32,
}

impl crate::packet::Required for Childinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildAttr {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub val: u32,
}

impl crate::packet::Required for ChildAttr {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildBuff {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, required, tag = "2")]
    pub time: ChildTime,
}

impl crate::packet::Required for ChildBuff {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildDrop {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(int32, required, tag = "3")]
    pub number: i32,
}

impl crate::packet::Required for ChildDrop {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildFavor {
    #[prost(uint32, required, tag = "1")]
    pub lv: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
}

impl crate::packet::Required for ChildFavor {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildInfo {
    #[prost(uint32, required, tag = "1")]
    pub tid: u32,
    #[prost(message, required, tag = "2")]
    pub cur_time: ChildTime,
    #[prost(uint32, required, tag = "3")]
    pub mood: u32,
    #[prost(uint32, required, tag = "4")]
    pub money: u32,
    #[prost(uint32, required, tag = "5")]
    pub site_number: u32,
    #[prost(message, repeated, tag = "6")]
    pub attrs: Vec<ChildAttr>,
    #[prost(message, required, tag = "7")]
    pub favor: ChildFavor,
    #[prost(message, repeated, tag = "8")]
    pub items: Vec<ChildItem>,
    #[prost(message, repeated, tag = "9")]
    pub plan_history: Vec<ChildPlanHistory>,
    #[prost(uint32, repeated, tag = "10", packed = "false")]
    pub memorys: Vec<u32>,
    #[prost(message, repeated, tag = "11")]
    pub plans: Vec<ChildPlanCell>,
    #[prost(message, repeated, tag = "12")]
    pub polaroids: Vec<ChildPolaroid>,
    #[prost(uint32, required, tag = "13")]
    pub target: u32,
    #[prost(message, repeated, tag = "14")]
    pub tasks: Vec<ChildTask>,
    #[prost(uint32, repeated, tag = "15", packed = "false")]
    pub realized_wish: Vec<u32>,
    #[prost(message, repeated, tag = "16")]
    pub buffs: Vec<ChildBuff>,
    #[prost(string, required, tag = "17")]
    pub user_name: String,
    #[prost(uint32, repeated, tag = "18", packed = "false")]
    pub spec_events: Vec<u32>,
    #[prost(uint32, required, tag = "19")]
    pub can_trigger_home_event: u32,
    #[prost(uint32, repeated, tag = "20", packed = "false")]
    pub home_events: Vec<u32>,
    #[prost(uint32, repeated, tag = "21", packed = "false")]
    pub discount_event_id: Vec<u32>,
    #[prost(message, repeated, tag = "22")]
    pub shop: Vec<ChildShopData>,
    #[prost(message, repeated, tag = "23")]
    pub option_records: Vec<ChildOptionRecord>,
    #[prost(uint32, repeated, tag = "24", packed = "false")]
    pub favor_award_history: Vec<u32>,
    #[prost(uint32, required, tag = "25")]
    pub is_ending: u32,
    #[prost(uint32, required, tag = "26")]
    pub new_game_plus_count: u32,
    #[prost(uint32, required, tag = "27")]
    pub had_target_stage_award: u32,
    #[prost(uint32, required, tag = "28")]
    pub had_adjustment: u32,
    #[prost(uint32, required, tag = "29")]
    pub is_special_secretary_valid: u32,
    #[prost(uint32, required, tag = "30")]
    pub ending_buy_count: u32,
    #[prost(uint32, required, tag = "31")]
    pub memory_buy_count: u32,
    #[prost(uint32, required, tag = "32")]
    pub polaroid_buy_count: u32,
}

impl crate::packet::Required for ChildInfo {
    const REQUIRED: &'static [u32] =
        &[1, 2, 3, 4, 5, 7, 13, 17, 19, 25, 26, 27, 28, 29, 30, 31, 32];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildItem {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for ChildItem {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildOptionRecord {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for ChildOptionRecord {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildPlanCell {
    #[prost(uint32, required, tag = "1")]
    pub day: u32,
    #[prost(uint32, required, tag = "2")]
    pub index: u32,
    #[prost(message, repeated, tag = "3")]
    pub value: Vec<ChildPlanVal>,
}

impl crate::packet::Required for ChildPlanCell {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildPlanHistory {
    #[prost(uint32, required, tag = "1")]
    pub plan_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for ChildPlanHistory {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildPlanResult {
    #[prost(uint32, required, tag = "1")]
    pub day: u32,
    #[prost(uint32, required, tag = "2")]
    pub index: u32,
    #[prost(message, repeated, tag = "3")]
    pub plan_drops: Vec<ChildDrop>,
    #[prost(message, repeated, tag = "4")]
    pub event_drops: Vec<ChildDrop>,
    #[prost(message, repeated, tag = "5")]
    pub spec_event_drops: Vec<ChildDrop>,
}

impl crate::packet::Required for ChildPlanResult {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildPlanVal {
    #[prost(uint32, optional, tag = "1")]
    pub plan_id: Option<u32>,
    #[prost(uint32, optional, tag = "2")]
    pub event_id: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub spec_event_id: Option<u32>,
}

impl crate::packet::Required for ChildPlanVal {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildPolaroid {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, required, tag = "2")]
    pub time: ChildTime,
}

impl crate::packet::Required for ChildPolaroid {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildProgress {
    #[prost(uint32, required, tag = "1")]
    pub task_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
}

impl crate::packet::Required for ChildProgress {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildShopData {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub goods: Vec<ChildShopGoods>,
}

impl crate::packet::Required for ChildShopData {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildShopGoods {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for ChildShopGoods {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildSiteOption {
    #[prost(uint32, required, tag = "1")]
    pub site_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub option_ids: Vec<u32>,
}

impl crate::packet::Required for ChildSiteOption {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildTask {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
}

impl crate::packet::Required for ChildTask {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ChildTime {
    #[prost(uint32, required, tag = "1")]
    pub month: u32,
    #[prost(uint32, required, tag = "2")]
    pub week: u32,
    #[prost(uint32, required, tag = "3")]
    pub day: u32,
}

impl crate::packet::Required for ChildTime {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cmdcollection {
    #[prost(uint32, required, tag = "1")]
    pub progress: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub progress_list: Vec<u32>,
    #[prost(uint32, required, tag = "3")]
    pub random_id: u32,
}

impl crate::packet::Required for Cmdcollection {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Collectioninfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub finish_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub over_time: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Collectioninfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Colorinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub number: u32,
}

impl crate::packet::Required for Colorinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Commanderboxinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pool_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub finish_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub begin_time: u32,
}

impl crate::packet::Required for Commanderboxinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Commanderhomeslot {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub op_flag: u32,
    #[prost(uint32, required, tag = "3")]
    pub exp_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub commander_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub style: u32,
    #[prost(uint32, optional, tag = "6")]
    pub commander_level: Option<u32>,
    #[prost(uint32, optional, tag = "7")]
    pub commander_exp: Option<u32>,
    #[prost(uint32, required, tag = "8")]
    pub cache_exp: u32,
}

impl crate::packet::Required for Commanderhomeslot {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Commanderinchallenge {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(message, required, tag = "2")]
    pub commanderinfo: Commanderinfo,
}

impl crate::packet::Required for Commanderinchallenge {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Commanderinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub template_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub level: u32,
    #[prost(uint32, required, tag = "4")]
    pub exp: u32,
    #[prost(uint32, required, tag = "5")]
    pub is_locked: u32,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub ability: Vec<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub ability_origin: Vec<u32>,
    #[prost(uint32, required, tag = "8")]
    pub ability_time: u32,
    #[prost(message, repeated, tag = "9")]
    pub skill: Vec<Skillinfo>,
    #[prost(uint32, required, tag = "10")]
    pub used_pt: u32,
    #[prost(string, required, tag = "11")]
    pub name: String,
    #[prost(uint32, required, tag = "12")]
    pub rename_time: u32,
    #[prost(uint32, optional, tag = "13")]
    pub home_clean_time: Option<u32>,
    #[prost(uint32, optional, tag = "14")]
    pub home_play_time: Option<u32>,
    #[prost(uint32, optional, tag = "15")]
    pub home_feed_time: Option<u32>,
}

impl crate::packet::Required for Commanderinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 8, 10, 11, 12];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Commandersinfo {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
}

impl crate::packet::Required for Commandersinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CommanderExp {
    #[prost(uint32, required, tag = "1")]
    pub commander_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
}

impl crate::packet::Required for CommanderExp {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CommInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(uint32, required, tag = "3")]
    pub read_flag: u32,
    #[prost(message, repeated, tag = "4")]
    pub reply_list: Vec<Keyvalue>,
}

impl crate::packet::Required for CommInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cooldown {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub timestamp: u32,
}

impl crate::packet::Required for Cooldown {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Countinfo {
    #[prost(uint32, required, tag = "1")]
    pub step_count: u32,
    #[prost(uint32, required, tag = "2")]
    pub treasure_count: u32,
    #[prost(uint32, required, tag = "3")]
    pub task_progress: u32,
    #[prost(uint32, required, tag = "4")]
    pub activate_count: u32,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub collection_list: Vec<u32>,
}

impl crate::packet::Required for Countinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs10018 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs10018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs10020 {
    #[prost(uint32, required, tag = "1")]
    pub login_type: u32,
    #[prost(string, required, tag = "2")]
    pub arg1: String,
    #[prost(string, optional, tag = "3")]
    pub arg2: Option<String>,
    #[prost(string, optional, tag = "4")]
    pub arg3: Option<String>,
    #[prost(string, optional, tag = "5")]
    pub arg4: Option<String>,
    #[prost(string, required, tag = "6")]
    pub check_key: String,
    #[prost(uint32, optional, tag = "7")]
    pub device: Option<u32>,
}

impl crate::packet::Required for Cs10020 {
    const REQUIRED: &'static [u32] = &[1, 2, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs10022 {
    #[prost(uint32, required, tag = "1")]
    pub account_id: u32,
    #[prost(string, required, tag = "2")]
    pub server_ticket: String,
    #[prost(string, required, tag = "3")]
    pub platform: String,
    #[prost(uint32, required, tag = "4")]
    pub serverid: u32,
    #[prost(string, required, tag = "5")]
    pub check_key: String,
    #[prost(string, required, tag = "6")]
    pub device_id: String,
}

impl crate::packet::Required for Cs10022 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs10800 {
    #[prost(uint32, required, tag = "1")]
    pub state: u32,
    #[prost(string, required, tag = "2")]
    pub platform: String,
}

impl crate::packet::Required for Cs10800 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs10802 {
    #[prost(uint32, required, tag = "1")]
    pub state: u32,
    #[prost(uint32, required, tag = "2")]
    pub platform: u32,
}

impl crate::packet::Required for Cs10802 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs10996 {
    #[prost(uint32, required, tag = "1")]
    pub state: u32,
    #[prost(string, required, tag = "2")]
    pub platform: String,
}

impl crate::packet::Required for Cs10996 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11007 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
}

impl crate::packet::Required for Cs11007 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11009 {
    #[prost(string, required, tag = "1")]
    pub adv: String,
}

impl crate::packet::Required for Cs11009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11011 {
    #[prost(message, repeated, tag = "1")]
    pub character: Vec<Kvdata>,
}

impl crate::packet::Required for Cs11011 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11013 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub number: u32,
}

impl crate::packet::Required for Cs11013 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11016 {
    #[prost(uint32, required, tag = "1")]
    pub guide_index: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11016 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11017 {
    #[prost(uint32, required, tag = "1")]
    pub story_id: u32,
}

impl crate::packet::Required for Cs11017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11019 {
    #[prost(uint32, required, tag = "1")]
    pub flag_id: u32,
}

impl crate::packet::Required for Cs11019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11021 {
    #[prost(uint32, required, tag = "1")]
    pub flag_id: u32,
}

impl crate::packet::Required for Cs11021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11023 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11025 {
    #[prost(uint32, required, tag = "1")]
    pub survey_id: u32,
}

impl crate::packet::Required for Cs11025 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11027 {
    #[prost(uint32, required, tag = "1")]
    pub survey_id: u32,
}

impl crate::packet::Required for Cs11027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11029 {
    #[prost(uint32, required, tag = "1")]
    pub track_typ: u32,
    #[prost(uint32, required, tag = "2")]
    pub int_arg1: u32,
    #[prost(uint32, required, tag = "3")]
    pub int_arg2: u32,
    #[prost(uint32, required, tag = "4")]
    pub int_arg3: u32,
    #[prost(string, required, tag = "5")]
    pub str_arg1: String,
}

impl crate::packet::Required for Cs11029 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11030 {
    #[prost(uint32, required, tag = "1")]
    pub livingarea_cover_id: u32,
}

impl crate::packet::Required for Cs11030 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11032 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub story_ids: Vec<u32>,
}

impl crate::packet::Required for Cs11032 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11034 {
    #[prost(uint32, required, tag = "1")]
    pub loading_pic_open_flag: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub loading_pic_id_list_1: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub loading_pic_id_list_2: Vec<u32>,
}

impl crate::packet::Required for Cs11034 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11100 {
    #[prost(string, required, tag = "1")]
    pub cmd: String,
    #[prost(string, optional, tag = "2")]
    pub arg1: Option<String>,
    #[prost(string, optional, tag = "3")]
    pub arg2: Option<String>,
    #[prost(string, optional, tag = "4")]
    pub arg3: Option<String>,
    #[prost(string, optional, tag = "5")]
    pub arg4: Option<String>,
}

impl crate::packet::Required for Cs11100 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11202 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub cmd: u32,
    #[prost(uint32, optional, tag = "3")]
    pub arg1: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub arg2: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    pub arg3: Option<u32>,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub arg_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub arg_list2: Vec<u32>,
    #[prost(message, repeated, tag = "8")]
    pub kvargs1: Vec<Kvdata>,
}

impl crate::packet::Required for Cs11202 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11204 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub group_list: Vec<Groupinfo>,
}

impl crate::packet::Required for Cs11204 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11206 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
}

impl crate::packet::Required for Cs11206 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11208 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub typ: u32,
}

impl crate::packet::Required for Cs11208 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11214 {
    #[prost(uint32, required, tag = "1")]
    pub activity_re_id: u32,
}

impl crate::packet::Required for Cs11214 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11216 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
}

impl crate::packet::Required for Cs11216 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11401 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
}

impl crate::packet::Required for Cs11401 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11501 {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub device: u32,
}

impl crate::packet::Required for Cs11501 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11504 {
    #[prost(string, required, tag = "1")]
    pub pay_id: String,
    #[prost(string, required, tag = "2")]
    pub pay_id_bili: String,
}

impl crate::packet::Required for Cs11504 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11506 {
    #[prost(uint32, required, tag = "1")]
    pub state: u32,
}

impl crate::packet::Required for Cs11506 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11508 {
    #[prost(string, required, tag = "1")]
    pub key: String,
    #[prost(string, required, tag = "2")]
    pub platform: String,
}

impl crate::packet::Required for Cs11508 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11510 {
    #[prost(string, required, tag = "1")]
    pub pay_id: String,
    #[prost(uint32, required, tag = "2")]
    pub code: u32,
}

impl crate::packet::Required for Cs11510 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11513 {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub device: u32,
}

impl crate::packet::Required for Cs11513 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11515 {
    #[prost(string, required, tag = "1")]
    pub key: String,
}

impl crate::packet::Required for Cs11515 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11601 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11601 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11603 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11603 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11605 {
    #[prost(string, required, tag = "1")]
    pub password: String,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub system_list: Vec<u32>,
    #[prost(string, required, tag = "3")]
    pub notice: String,
}

impl crate::packet::Required for Cs11605 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11607 {
    #[prost(string, required, tag = "1")]
    pub password: String,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub system_list: Vec<u32>,
}

impl crate::packet::Required for Cs11607 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11609 {
    #[prost(string, required, tag = "1")]
    pub password: String,
}

impl crate::packet::Required for Cs11609 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11701 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub cmd: u32,
}

impl crate::packet::Required for Cs11701 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11703 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub discuss: u32,
    #[prost(uint32, required, tag = "3")]
    pub index: u32,
}

impl crate::packet::Required for Cs11703 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11705 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub id_list: Vec<u32>,
}

impl crate::packet::Required for Cs11705 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11710 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11710 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11712 {
    #[prost(uint32, required, tag = "1")]
    pub chat_group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub chat_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub value: u32,
}

impl crate::packet::Required for Cs11712 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11714 {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin_id: u32,
}

impl crate::packet::Required for Cs11714 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11716 {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
}

impl crate::packet::Required for Cs11716 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11718 {
    #[prost(uint32, required, tag = "1")]
    pub chat_group_id: u32,
}

impl crate::packet::Required for Cs11718 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11720 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub chat_group_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs11720 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11722 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub chat_group_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs11722 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11751 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11751 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11753 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11753 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11755 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11755 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11800 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11800 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12002 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, required, tag = "3")]
    pub costtype: u32,
}

impl crate::packet::Required for Cs12002 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12004 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs12004 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12006 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub equip_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub pos: u32,
    #[prost(uint32, required, tag = "4")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs12006 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12008 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub pos_list: Vec<u32>,
}

impl crate::packet::Required for Cs12008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12011 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub remould_id: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub material_id: Vec<u32>,
}

impl crate::packet::Required for Cs12011 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12017 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub material_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs12017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12020 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs12020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12022 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ship_id_list: Vec<u32>,
    #[prost(uint32, required, tag = "2")]
    pub is_locked: u32,
}

impl crate::packet::Required for Cs12022 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12025 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub pos_list: Vec<u32>,
}

impl crate::packet::Required for Cs12025 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12027 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub material_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs12027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12029 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for Cs12029 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12032 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs12032 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12034 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
}

impl crate::packet::Required for Cs12034 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12036 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub equip_skin_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub pos: u32,
}

impl crate::packet::Required for Cs12036 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12038 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs12038 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12040 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub flag: u32,
}

impl crate::packet::Required for Cs12040 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12043 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs12043 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12045 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs12045 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12047 {
    #[prost(uint32, required, tag = "1")]
    pub ship_tid: u32,
}

impl crate::packet::Required for Cs12047 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12102 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_list: Vec<u32>,
}

impl crate::packet::Required for Cs12102 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12104 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
}

impl crate::packet::Required for Cs12104 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12202 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub skin_shadow: u32,
}

impl crate::packet::Required for Cs12202 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12204 {
    #[prost(uint32, required, tag = "1")]
    pub flag: u32,
}

impl crate::packet::Required for Cs12204 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12206 {
    #[prost(uint32, required, tag = "1")]
    pub flag: u32,
}

impl crate::packet::Required for Cs12206 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12208 {
    #[prost(message, repeated, tag = "1")]
    pub ship_shadow_list: Vec<Kvdata2>,
}

impl crate::packet::Required for Cs12208 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12210 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin_shadow_id: u32,
}

impl crate::packet::Required for Cs12210 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12212 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs12212 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12299 {
    #[prost(uint32, required, tag = "1")]
    pub num: u32,
}

impl crate::packet::Required for Cs12299 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12301 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub id_list: Vec<u32>,
}

impl crate::packet::Required for Cs12301 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12400 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs12400 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12402 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub id_list: Vec<u32>,
}

impl crate::packet::Required for Cs12402 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12404 {
    #[prost(message, repeated, tag = "1")]
    pub item_list: Vec<PtOldLoverItem>,
}

impl crate::packet::Required for Cs12404 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12406 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs12406 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12408 {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
}

impl crate::packet::Required for Cs12408 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs12410 {
    #[prost(uint32, required, tag = "1")]
    pub letter_id: u32,
}

impl crate::packet::Required for Cs12410 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13003 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs13003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13005 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs13005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13007 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs13007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13009 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs13009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13012 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(uint32, required, tag = "3")]
    pub num: u32,
    #[prost(uint32, required, tag = "4")]
    pub ticket_num: u32,
}

impl crate::packet::Required for Cs13012 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13014 {
    #[prost(uint32, required, tag = "1")]
    pub num: u32,
}

impl crate::packet::Required for Cs13014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13016 {
    #[prost(uint32, required, tag = "1")]
    pub ticket_num_1: u32,
    #[prost(uint32, required, tag = "2")]
    pub ticket_num_3: u32,
}

impl crate::packet::Required for Cs13016 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13018 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub map_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs13018 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13101 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, required, tag = "2")]
    pub fleet: FleetInfo,
    #[prost(uint32, optional, tag = "3")]
    pub operation_item: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub loop_flag: Option<u32>,
    #[prost(message, repeated, tag = "5")]
    pub fleet_duties: Vec<Fleetdutykeyvaluepair>,
}

impl crate::packet::Required for Cs13101 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13109 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs13109 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13111 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs13111 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13301 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs13301 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13501 {
    #[prost(uint32, required, tag = "1")]
    pub active_id: u32,
}

impl crate::packet::Required for Cs13501 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13503 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs13503 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13505 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs13505 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs13507 {
    #[prost(uint32, required, tag = "1")]
    pub chapter_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
    #[prost(uint32, required, tag = "3")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs13507 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14002 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
    #[prost(uint32, required, tag = "3")]
    pub lv: u32,
}

impl crate::packet::Required for Cs14002 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14004 {
    #[prost(uint32, required, tag = "1")]
    pub equip_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub lv: u32,
}

impl crate::packet::Required for Cs14004 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14006 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for Cs14006 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14008 {
    #[prost(message, repeated, tag = "1")]
    pub equip_list: Vec<Equipinfo>,
}

impl crate::packet::Required for Cs14008 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14010 {
    #[prost(uint32, required, tag = "1")]
    pub equip_id: u32,
}

impl crate::packet::Required for Cs14010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14013 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
    #[prost(uint32, required, tag = "3")]
    pub upgrade_id: u32,
}

impl crate::packet::Required for Cs14013 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14015 {
    #[prost(uint32, required, tag = "1")]
    pub equip_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub upgrade_id: u32,
}

impl crate::packet::Required for Cs14015 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14201 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub spweapon_id: u32,
}

impl crate::packet::Required for Cs14201 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14203 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub spweapon_id: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub item_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub spweapon_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs14203 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14205 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub spweapon_id: u32,
}

impl crate::packet::Required for Cs14205 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14207 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub spweapon_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub cmd: u32,
}

impl crate::packet::Required for Cs14207 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs14209 {
    #[prost(uint32, required, tag = "1")]
    pub template_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub item_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub spweapon_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs14209 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs15002 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub arg: Vec<u32>,
}

impl crate::packet::Required for Cs15002 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs15004 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Cs15004 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs15006 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for Cs15006 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs15008 {
    #[prost(message, repeated, tag = "1")]
    pub item_list: Vec<Iteminfo>,
}

impl crate::packet::Required for Cs15008 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs15010 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs15010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs15012 {
    #[prost(message, repeated, tag = "1")]
    pub use_list: Vec<Cs15002>,
}

impl crate::packet::Required for Cs15012 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs15300 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(string, required, tag = "2")]
    pub ver_str: String,
}

impl crate::packet::Required for Cs15300 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs16001 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub number: u32,
}

impl crate::packet::Required for Cs16001 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs16106 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs16106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs16201 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(uint32, required, tag = "3")]
    pub count: u32,
}

impl crate::packet::Required for Cs16201 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs16205 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub cost_type: u32,
}

impl crate::packet::Required for Cs16205 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17005 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub award_index: u32,
}

impl crate::packet::Required for Cs17005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17101 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group_id: u32,
}

impl crate::packet::Required for Cs17101 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17103 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group_id: u32,
    #[prost(string, required, tag = "2")]
    pub context: String,
}

impl crate::packet::Required for Cs17103 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17105 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub discuss_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub good_or_bad: u32,
}

impl crate::packet::Required for Cs17105 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17107 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group_id: u32,
}

impl crate::packet::Required for Cs17107 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17109 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub discuss_id: u32,
    #[prost(string, required, tag = "3")]
    pub reason: String,
}

impl crate::packet::Required for Cs17109 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17201 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs17201 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17203 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs17203 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17301 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs17301 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17401 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub medal_id: Vec<u32>,
    #[prost(uint32, required, tag = "2")]
    pub fixed_const: u32,
}

impl crate::packet::Required for Cs17401 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17501 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs17501 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17503 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs17503 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17505 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub action: u32,
}

impl crate::packet::Required for Cs17505 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17507 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub action: u32,
}

impl crate::packet::Required for Cs17507 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17509 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs17509 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17511 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub action: u32,
}

impl crate::packet::Required for Cs17511 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17513 {
    #[prost(uint32, required, tag = "1")]
    pub music_no: u32,
    #[prost(uint32, required, tag = "2")]
    pub music_mode: u32,
}

impl crate::packet::Required for Cs17513 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17601 {
    #[prost(uint32, required, tag = "1")]
    pub shipgroup: u32,
}

impl crate::packet::Required for Cs17601 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17603 {
    #[prost(uint32, required, tag = "1")]
    pub shipgroup: u32,
    #[prost(string, required, tag = "2")]
    pub eqcode: String,
}

impl crate::packet::Required for Cs17603 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17605 {
    #[prost(uint32, required, tag = "1")]
    pub shipgroup: u32,
    #[prost(uint32, required, tag = "2")]
    pub shareid: u32,
}

impl crate::packet::Required for Cs17605 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs17607 {
    #[prost(uint32, required, tag = "1")]
    pub shipgroup: u32,
    #[prost(uint32, required, tag = "2")]
    pub shareid: u32,
    #[prost(uint32, required, tag = "3")]
    pub report_type: u32,
}

impl crate::packet::Required for Cs17607 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs18001 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs18001 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs18003 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs18003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs18008 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub vanguard_ship_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub main_ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs18008 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs18102 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs18102 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs18104 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs18104 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs18201 {
    #[prost(uint32, required, tag = "1")]
    pub page: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, optional, tag = "3")]
    pub act_id: Option<u32>,
}

impl crate::packet::Required for Cs18201 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs18203 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, optional, tag = "2")]
    pub act_id: Option<u32>,
}

impl crate::packet::Required for Cs18203 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19002 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs19002 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19004 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs19004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19006 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub furniture_id: Vec<u32>,
    #[prost(uint32, required, tag = "2")]
    pub currency: u32,
}

impl crate::packet::Required for Cs19006 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19008 {
    #[prost(uint32, required, tag = "1")]
    pub floor: u32,
    #[prost(message, repeated, tag = "2")]
    pub furniture_put_list: Vec<Furnitureputinfo>,
}

impl crate::packet::Required for Cs19008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19009 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs19009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19011 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs19011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19013 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs19013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19016 {
    #[prost(string, required, tag = "1")]
    pub name: String,
}

impl crate::packet::Required for Cs19016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19018 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs19018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19020 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(message, repeated, tag = "3")]
    pub furniture_put_list: Vec<Furnitureputinfo>,
}

impl crate::packet::Required for Cs19020 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19022 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs19022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19024 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs19024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19026 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs19026 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19101 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
}

impl crate::packet::Required for Cs19101 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19103 {
    #[prost(int32, required, tag = "1")]
    pub typ: i32,
}

impl crate::packet::Required for Cs19103 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19105 {
    #[prost(int32, required, tag = "1")]
    pub typ: i32,
}

impl crate::packet::Required for Cs19105 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19107 {
    #[prost(int32, required, tag = "1")]
    pub typ: i32,
}

impl crate::packet::Required for Cs19107 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19109 {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(message, repeated, tag = "3")]
    pub furniture_put_list: Vec<Furnitureputinfo>,
    #[prost(string, required, tag = "4")]
    pub icon_image_md5: String,
    #[prost(string, required, tag = "5")]
    pub image_md5: String,
}

impl crate::packet::Required for Cs19109 {
    const REQUIRED: &'static [u32] = &[1, 2, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19111 {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
}

impl crate::packet::Required for Cs19111 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19113 {
    #[prost(string, required, tag = "1")]
    pub theme_id: String,
}

impl crate::packet::Required for Cs19113 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19115 {
    #[prost(int32, required, tag = "1")]
    pub typ: i32,
}

impl crate::packet::Required for Cs19115 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19117 {
    #[prost(int32, required, tag = "1")]
    pub typ: i32,
    #[prost(int32, required, tag = "2")]
    pub page: i32,
    #[prost(int32, required, tag = "3")]
    pub num: i32,
}

impl crate::packet::Required for Cs19117 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19119 {
    #[prost(string, required, tag = "1")]
    pub theme_id: String,
    #[prost(uint32, required, tag = "2")]
    pub upload_time: u32,
}

impl crate::packet::Required for Cs19119 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19121 {
    #[prost(string, required, tag = "1")]
    pub theme_id: String,
    #[prost(uint32, required, tag = "2")]
    pub upload_time: u32,
}

impl crate::packet::Required for Cs19121 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19123 {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
}

impl crate::packet::Required for Cs19123 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19125 {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
}

impl crate::packet::Required for Cs19125 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19127 {
    #[prost(string, required, tag = "1")]
    pub theme_id: String,
}

impl crate::packet::Required for Cs19127 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19129 {
    #[prost(uint32, required, tag = "1")]
    pub target_id: u32,
    #[prost(string, required, tag = "2")]
    pub target_name: String,
    #[prost(string, required, tag = "3")]
    pub theme_id: String,
    #[prost(string, required, tag = "4")]
    pub theme_name: String,
    #[prost(uint32, required, tag = "5")]
    pub reason: u32,
}

impl crate::packet::Required for Cs19129 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs19131 {
    #[prost(string, repeated, tag = "1", packed = "false")]
    pub id_list: Vec<String>,
}

impl crate::packet::Required for Cs19131 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20005 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub choice_award: Vec<Dropinfo>,
}

impl crate::packet::Required for Cs20005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20007 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs20007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20009 {
    #[prost(message, repeated, tag = "1")]
    pub progressinfo: Vec<TaskUpdate>,
}

impl crate::packet::Required for Cs20009 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20011 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub id_list: Vec<u32>,
}

impl crate::packet::Required for Cs20011 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20013 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub item_cost: u32,
}

impl crate::packet::Required for Cs20013 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20016 {
    #[prost(uint32, required, tag = "1")]
    pub event_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub event_target: u32,
    #[prost(uint32, required, tag = "3")]
    pub event_count: u32,
}

impl crate::packet::Required for Cs20016 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20106 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs20106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20108 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub id: Vec<u32>,
}

impl crate::packet::Required for Cs20108 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20110 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs20110 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20205 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub task_ids: Vec<u32>,
}

impl crate::packet::Required for Cs20205 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20207 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub task_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub item_cost: u32,
}

impl crate::packet::Required for Cs20207 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs20209 {
    #[prost(message, repeated, tag = "1")]
    pub progressinfo: Vec<ActTaskUpdate>,
}

impl crate::packet::Required for Cs20209 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21000 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21000 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21002 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub open_flag: Vec<u32>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub close_flag: Vec<u32>,
}

impl crate::packet::Required for Cs21002 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21004 {
    #[prost(string, required, tag = "1")]
    pub name: String,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21004 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21006 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21008 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21010 {
    #[prost(uint32, required, tag = "1")]
    pub level: u32,
}

impl crate::packet::Required for Cs21010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21012 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21014 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(message, repeated, tag = "2")]
    pub item_list: Vec<PbIslandItem>,
}

impl crate::packet::Required for Cs21014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21016 {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
}

impl crate::packet::Required for Cs21016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21018 {
    #[prost(message, repeated, tag = "1")]
    pub goods_list: Vec<Kvdata2>,
}

impl crate::packet::Required for Cs21018 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21020 {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
}

impl crate::packet::Required for Cs21020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21022 {
    #[prost(uint32, required, tag = "1")]
    pub target_pt: u32,
}

impl crate::packet::Required for Cs21022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21024 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21026 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub arg: Vec<u32>,
}

impl crate::packet::Required for Cs21026 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21030 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21030 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21032 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub task_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs21032 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21034 {
    #[prost(uint32, required, tag = "1")]
    pub task_id: u32,
}

impl crate::packet::Required for Cs21034 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21036 {
    #[prost(uint32, required, tag = "1")]
    pub task_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub target_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub target_count: u32,
}

impl crate::packet::Required for Cs21036 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21038 {
    #[prost(uint32, required, tag = "1")]
    pub task_id: u32,
}

impl crate::packet::Required for Cs21038 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21041 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub task_ids: Vec<u32>,
}

impl crate::packet::Required for Cs21041 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21050 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub id_list: Vec<u32>,
}

impl crate::packet::Required for Cs21050 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21052 {
    #[prost(message, repeated, tag = "1")]
    pub event_list: Vec<PbIslandAchievent>,
}

impl crate::packet::Required for Cs21052 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21060 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub point_id: u32,
}

impl crate::packet::Required for Cs21060 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21062 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub point_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub end_result: u32,
}

impl crate::packet::Required for Cs21062 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21064 {
    #[prost(uint32, required, tag = "1")]
    pub bait_id: u32,
}

impl crate::packet::Required for Cs21064 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21066 {
    #[prost(message, repeated, tag = "1")]
    pub makes: Vec<PbIslandMake>,
}

impl crate::packet::Required for Cs21066 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21200 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
}

impl crate::packet::Required for Cs21200 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21202 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(string, optional, tag = "2")]
    pub code: Option<String>,
}

impl crate::packet::Required for Cs21202 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21204 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
}

impl crate::packet::Required for Cs21204 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21208 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
}

impl crate::packet::Required for Cs21208 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21209 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub obj_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub slot_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub op: u32,
    #[prost(uint32, required, tag = "5")]
    pub status: u32,
    #[prost(uint32, required, tag = "6")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21209 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21211 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub sync_ob_list: Vec<PbSyncObject>,
}

impl crate::packet::Required for Cs21211 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21213 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub map_id: u32,
}

impl crate::packet::Required for Cs21213 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21215 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
}

impl crate::packet::Required for Cs21215 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21229 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(message, required, tag = "2")]
    pub player_position: PbPlayerPosRecord,
}

impl crate::packet::Required for Cs21229 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21230 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
}

impl crate::packet::Required for Cs21230 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21240 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "3")]
    pub num: u32,
}

impl crate::packet::Required for Cs21240 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21243 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
}

impl crate::packet::Required for Cs21243 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21245 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub friend_list: Vec<u32>,
    #[prost(uint32, required, tag = "2")]
    pub map_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub price: u32,
}

impl crate::packet::Required for Cs21245 {
    const REQUIRED: &'static [u32] = &[2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21300 {
    #[prost(uint32, required, tag = "1")]
    pub open_flag: u32,
}

impl crate::packet::Required for Cs21300 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21302 {
    #[prost(uint32, required, tag = "1")]
    pub cmd: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub user_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs21302 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21305 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21305 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21307 {
    #[prost(message, required, tag = "1")]
    pub update_data: PbPlacementData,
}

impl crate::packet::Required for Cs21307 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21310 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
}

impl crate::packet::Required for Cs21310 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21312 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub friend_list: Vec<u32>,
}

impl crate::packet::Required for Cs21312 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21315 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub user_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs21315 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21317 {
    #[prost(message, required, tag = "1")]
    pub theme: PbPlacementTheme,
}

impl crate::packet::Required for Cs21317 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21319 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs21319 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21321 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs21321 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21323 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(string, required, tag = "2")]
    pub content: String,
}

impl crate::packet::Required for Cs21323 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21326 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
}

impl crate::packet::Required for Cs21326 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21328 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(string, required, tag = "2")]
    pub picture: String,
}

impl crate::packet::Required for Cs21328 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21330 {
    #[prost(string, required, tag = "1")]
    pub visit_word: String,
}

impl crate::packet::Required for Cs21330 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21332 {
    #[prost(message, repeated, tag = "1")]
    pub flag_list: Vec<PbSetFlag>,
}

impl crate::packet::Required for Cs21332 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21334 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
}

impl crate::packet::Required for Cs21334 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21336 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub label_id: u32,
}

impl crate::packet::Required for Cs21336 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21338 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub group_list: Vec<u32>,
}

impl crate::packet::Required for Cs21338 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21340 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub cond_id: u32,
}

impl crate::packet::Required for Cs21340 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21343 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub book_ids: Vec<u32>,
}

impl crate::packet::Required for Cs21343 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21345 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub book_ids: Vec<u32>,
}

impl crate::packet::Required for Cs21345 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21347 {
    #[prost(uint32, required, tag = "1")]
    pub lv: u32,
}

impl crate::packet::Required for Cs21347 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21401 {
    #[prost(uint32, required, tag = "1")]
    pub slot_id: u32,
}

impl crate::packet::Required for Cs21401 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21403 {
    #[prost(uint32, required, tag = "1")]
    pub slot_id: u32,
}

impl crate::packet::Required for Cs21403 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21405 {
    #[prost(uint32, required, tag = "1")]
    pub slot_id: u32,
}

impl crate::packet::Required for Cs21405 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21408 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_slot_id: u32,
}

impl crate::packet::Required for Cs21408 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21410 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21410 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21412 {
    #[prost(uint32, required, tag = "1")]
    pub lv: u32,
}

impl crate::packet::Required for Cs21412 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21414 {
    #[prost(uint32, required, tag = "1")]
    pub order_id: u32,
}

impl crate::packet::Required for Cs21414 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21416 {
    #[prost(uint32, required, tag = "1")]
    pub ship_slot_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub item_id: Vec<u32>,
}

impl crate::packet::Required for Cs21416 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21418 {
    #[prost(uint32, required, tag = "1")]
    pub trade_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub post_list: Vec<PbTradePost>,
    #[prost(message, repeated, tag = "3")]
    pub food_list: Vec<PbTradeFood>,
    #[prost(message, required, tag = "4")]
    pub presell: PbTradePresell,
}

impl crate::packet::Required for Cs21418 {
    const REQUIRED: &'static [u32] = &[1, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21420 {
    #[prost(uint32, required, tag = "1")]
    pub trade_id: u32,
}

impl crate::packet::Required for Cs21420 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21423 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub target_id: u32,
    #[prost(message, repeated, tag = "3")]
    pub tickets: Vec<PbSpeedupTicket>,
}

impl crate::packet::Required for Cs21423 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21425 {
    #[prost(message, repeated, tag = "1")]
    pub ticket_keys: Vec<PbSpeedupKey>,
}

impl crate::packet::Required for Cs21425 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21427 {
    #[prost(uint32, required, tag = "2")]
    pub area_id: u32,
    #[prost(message, repeated, tag = "3")]
    pub tickets: Vec<PbSpeedupTicket>,
}

impl crate::packet::Required for Cs21427 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21429 {
    #[prost(uint32, required, tag = "1")]
    pub slot_id: u32,
}

impl crate::packet::Required for Cs21429 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21431 {
    #[prost(uint32, required, tag = "1")]
    pub slot_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub appoint_id: u32,
}

impl crate::packet::Required for Cs21431 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21501 {
    #[prost(uint32, required, tag = "1")]
    pub build_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub area_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub formula_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub num: u32,
}

impl crate::packet::Required for Cs21501 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21503 {
    #[prost(uint32, required, tag = "1")]
    pub build_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub area_id: u32,
}

impl crate::packet::Required for Cs21503 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21505 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub build_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub area_id: u32,
}

impl crate::packet::Required for Cs21505 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21507 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub build_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub area_id: u32,
}

impl crate::packet::Required for Cs21507 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21509 {
    #[prost(uint32, required, tag = "1")]
    pub build_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub slot_list: Vec<u32>,
    #[prost(uint32, required, tag = "3")]
    pub formula_id: u32,
}

impl crate::packet::Required for Cs21509 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21511 {
    #[prost(uint32, required, tag = "1")]
    pub build_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub area_ids: Vec<u32>,
}

impl crate::packet::Required for Cs21511 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21516 {
    #[prost(uint32, required, tag = "1")]
    pub build_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub slot_list: Vec<u32>,
}

impl crate::packet::Required for Cs21516 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21520 {
    #[prost(uint32, required, tag = "1")]
    pub tech_id: u32,
}

impl crate::packet::Required for Cs21520 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21522 {
    #[prost(uint32, required, tag = "1")]
    pub tech_id: u32,
}

impl crate::packet::Required for Cs21522 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21524 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub gather_id: u32,
}

impl crate::packet::Required for Cs21524 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21526 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub gather_id: u32,
}

impl crate::packet::Required for Cs21526 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21529 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub fragment_id: u32,
}

impl crate::packet::Required for Cs21529 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21531 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub fragment_id: u32,
}

impl crate::packet::Required for Cs21531 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21533 {
    #[prost(uint32, required, tag = "1")]
    pub collect_id: u32,
}

impl crate::packet::Required for Cs21533 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21537 {
    #[prost(uint32, required, tag = "1")]
    pub build_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub area_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub add_num: u32,
}

impl crate::packet::Required for Cs21537 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21539 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_list: Vec<u32>,
}

impl crate::packet::Required for Cs21539 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21541 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21541 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21601 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs21601 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21603 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs21603 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21605 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(message, repeated, tag = "3")]
    pub item_list: Vec<PbIslandItem>,
}

impl crate::packet::Required for Cs21605 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21607 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub item_list: Vec<PbIslandItem>,
}

impl crate::packet::Required for Cs21607 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21609 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs21609 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21611 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs21611 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21613 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub gift_id: u32,
}

impl crate::packet::Required for Cs21613 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21617 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub unload_dress: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub dress_list: Vec<PbIslandShipWear>,
    #[prost(uint32, required, tag = "4")]
    pub skin_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub color_id: u32,
}

impl crate::packet::Required for Cs21617 {
    const REQUIRED: &'static [u32] = &[1, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21619 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub color_id: u32,
}

impl crate::packet::Required for Cs21619 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21621 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub dress_id: Vec<u32>,
}

impl crate::packet::Required for Cs21621 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21624 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub dress_id: Vec<u32>,
}

impl crate::packet::Required for Cs21624 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21626 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub dress_list: Vec<PbIslandCurDress>,
    #[prost(message, repeated, tag = "3")]
    pub color_list: Vec<PbDressColor>,
}

impl crate::packet::Required for Cs21626 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21628 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub color_id: u32,
}

impl crate::packet::Required for Cs21628 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21630 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs21630 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21700 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub target_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub action_id: u32,
}

impl crate::packet::Required for Cs21700 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs21702 {
    #[prost(uint32, required, tag = "1")]
    pub npc_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub action_feedback_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs21702 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22009 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs22009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22011 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub books: Vec<ItemInfo>,
}

impl crate::packet::Required for Cs22011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22014 {
    #[prost(uint32, required, tag = "1")]
    pub roomid: u32,
}

impl crate::packet::Required for Cs22014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22101 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs22101 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22201 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub skill_pos: u32,
    #[prost(uint32, required, tag = "4")]
    pub item_id: u32,
}

impl crate::packet::Required for Cs22201 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22203 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs22203 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22302 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub index: u32,
}

impl crate::packet::Required for Cs22302 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs22304 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs22304 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23001 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23001 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23003 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23005 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub game_type: u32,
}

impl crate::packet::Required for Cs23005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23007 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
}

impl crate::packet::Required for Cs23007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23009 {
    #[prost(uint32, required, tag = "1")]
    pub team_id: u32,
}

impl crate::packet::Required for Cs23009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23011 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23013 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
}

impl crate::packet::Required for Cs23013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23015 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23017 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23019 {
    #[prost(uint32, required, tag = "1")]
    pub ready: u32,
}

impl crate::packet::Required for Cs23019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23021 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
}

impl crate::packet::Required for Cs23021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23023 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(string, required, tag = "2")]
    pub content: String,
}

impl crate::packet::Required for Cs23023 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23025 {
    #[prost(uint32, required, tag = "1")]
    pub game_type: u32,
}

impl crate::packet::Required for Cs23025 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23027 {
    #[prost(uint32, required, tag = "1")]
    pub progress: u32,
}

impl crate::packet::Required for Cs23027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23029 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub game_type: u32,
    #[prost(uint32, required, tag = "3")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs23029 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23103 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub arg_list: Vec<u32>,
}

impl crate::packet::Required for Cs23103 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23106 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs23106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23113 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs23113 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23402 {
    #[prost(uint32, required, tag = "1")]
    pub event_id: u32,
}

impl crate::packet::Required for Cs23402 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23405 {
    #[prost(uint32, required, tag = "1")]
    pub price: u32,
}

impl crate::packet::Required for Cs23405 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23409 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23409 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23413 {
    #[prost(uint32, required, tag = "1")]
    pub expression_id: u32,
}

impl crate::packet::Required for Cs23413 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23416 {
    #[prost(uint32, required, tag = "1")]
    pub switch: u32,
}

impl crate::packet::Required for Cs23416 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23418 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs23418 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23420 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23420 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23422 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23422 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23424 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23424 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23426 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23426 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23428 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23428 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23430 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs23430 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs24002 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub group_list: Vec<Groupinfo>,
    #[prost(uint32, required, tag = "3")]
    pub mode: u32,
}

impl crate::packet::Required for Cs24002 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs24009 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
}

impl crate::packet::Required for Cs24009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc24010 {
    #[prost(uint32, required, tag = "1")]
    pub score: u32,
}

impl crate::packet::Required for Sc24010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs24004 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
}

impl crate::packet::Required for Cs24004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs24011 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub mode: u32,
}

impl crate::packet::Required for Cs24011 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs24020 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs24020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs24022 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub challengeids: Vec<u32>,
}

impl crate::packet::Required for Cs24022 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25002 {
    #[prost(uint32, required, tag = "1")]
    pub boxid: u32,
}

impl crate::packet::Required for Cs25002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25004 {
    #[prost(uint32, required, tag = "1")]
    pub boxid: u32,
}

impl crate::packet::Required for Cs25004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25006 {
    #[prost(uint32, required, tag = "1")]
    pub groupid: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
    #[prost(uint32, required, tag = "3")]
    pub commanderid: u32,
}

impl crate::packet::Required for Cs25006 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25008 {
    #[prost(uint32, required, tag = "1")]
    pub targetid: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub materialid: Vec<u32>,
}

impl crate::packet::Required for Cs25008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25010 {
    #[prost(uint32, required, tag = "1")]
    pub commanderid: u32,
}

impl crate::packet::Required for Cs25010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25012 {
    #[prost(uint32, required, tag = "1")]
    pub commanderid: u32,
    #[prost(uint32, required, tag = "2")]
    pub targetid: u32,
    #[prost(uint32, required, tag = "3")]
    pub replaceid: u32,
}

impl crate::packet::Required for Cs25012 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25014 {
    #[prost(uint32, required, tag = "1")]
    pub commanderid: u32,
}

impl crate::packet::Required for Cs25014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25016 {
    #[prost(uint32, required, tag = "1")]
    pub commanderid: u32,
    #[prost(uint32, required, tag = "2")]
    pub flag: u32,
}

impl crate::packet::Required for Cs25016 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25018 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs25018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25020 {
    #[prost(string, required, tag = "1")]
    pub name: String,
    #[prost(uint32, required, tag = "2")]
    pub commanderid: u32,
}

impl crate::packet::Required for Cs25020 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25022 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub commandersid: Vec<Commandersinfo>,
}

impl crate::packet::Required for Cs25022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25024 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
}

impl crate::packet::Required for Cs25024 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25026 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs25026 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25028 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs25028 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25030 {
    #[prost(uint32, required, tag = "1")]
    pub slotidx: u32,
    #[prost(uint32, required, tag = "2")]
    pub commander_id: u32,
}

impl crate::packet::Required for Cs25030 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25032 {
    #[prost(uint32, required, tag = "1")]
    pub slotidx: u32,
    #[prost(uint32, required, tag = "2")]
    pub styleidx: u32,
}

impl crate::packet::Required for Cs25032 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25034 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs25034 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25036 {
    #[prost(uint32, required, tag = "1")]
    pub is_open: u32,
}

impl crate::packet::Required for Cs25036 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs25037 {
    #[prost(uint32, required, tag = "1")]
    pub item_cnt: u32,
    #[prost(uint32, required, tag = "2")]
    pub finish_cnt: u32,
    #[prost(uint32, required, tag = "3")]
    pub affect_cnt: u32,
}

impl crate::packet::Required for Cs25037 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26002 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26002 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26004 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub act_id: u32,
    #[prost(message, repeated, tag = "3")]
    pub cell_list: Vec<Cellsinfo>,
}

impl crate::packet::Required for Cs26004 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26006 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26006 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26008 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26021 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26031 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26031 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26041 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26041 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26043 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub goodsid: u32,
    #[prost(message, repeated, tag = "3")]
    pub selected: Vec<ActGoodsBuy>,
}

impl crate::packet::Required for Cs26043 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26051 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26051 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26053 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub recipe_id: u32,
    #[prost(message, repeated, tag = "3")]
    pub items: Vec<Kvdata>,
    #[prost(uint32, required, tag = "4")]
    pub times: u32,
}

impl crate::packet::Required for Cs26053 {
    const REQUIRED: &'static [u32] = &[1, 2, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26055 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub slots: Vec<BuffSlot>,
}

impl crate::packet::Required for Cs26055 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26060 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26060 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26062 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub roles: Vec<u32>,
}

impl crate::packet::Required for Cs26062 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26064 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub building_id: u32,
}

impl crate::packet::Required for Cs26064 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26066 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub group: u32,
    #[prost(uint32, required, tag = "3")]
    pub count: u32,
}

impl crate::packet::Required for Cs26066 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26068 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26068 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26070 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
}

impl crate::packet::Required for Cs26070 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26072 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26072 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26081 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26081 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26101 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs26101 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26103 {
    #[prost(uint32, required, tag = "1")]
    pub hubid: u32,
    #[prost(uint32, required, tag = "2")]
    pub cmd: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub args1: Vec<u32>,
}

impl crate::packet::Required for Cs26103 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26105 {
    #[prost(message, repeated, tag = "1")]
    pub combine: Vec<Cs26103>,
}

impl crate::packet::Required for Cs26105 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26106 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26108 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26108 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26110 {
    #[prost(uint32, required, tag = "1")]
    pub gameid: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
}

impl crate::packet::Required for Cs26110 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26111 {
    #[prost(uint32, required, tag = "1")]
    pub gameid: u32,
}

impl crate::packet::Required for Cs26111 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26122 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs26122 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26124 {
    #[prost(uint32, required, tag = "1")]
    pub times: u32,
}

impl crate::packet::Required for Cs26124 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26126 {
    #[prost(uint32, required, tag = "1")]
    pub roomid: u32,
    #[prost(uint32, required, tag = "2")]
    pub times: u32,
    #[prost(uint32, required, tag = "3")]
    pub score: u32,
}

impl crate::packet::Required for Cs26126 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26128 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs26128 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26150 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs26150 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26152 {
    #[prost(uint32, required, tag = "1")]
    pub goodsid: u32,
    #[prost(message, repeated, tag = "2")]
    pub selected: Vec<SelectInfo>,
}

impl crate::packet::Required for Cs26152 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26154 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs26154 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26156 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
}

impl crate::packet::Required for Cs26156 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26158 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_group_id: Vec<u32>,
}

impl crate::packet::Required for Cs26158 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs26160 {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub int_value: Option<u32>,
    #[prost(string, optional, tag = "3")]
    pub str_value: Option<String>,
}

impl crate::packet::Required for Cs26160 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27000 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27000 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27002 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27004 {
    #[prost(uint32, required, tag = "1")]
    pub siteid: u32,
    #[prost(uint32, required, tag = "2")]
    pub optionid: u32,
}

impl crate::packet::Required for Cs27004 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27006 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27008 {
    #[prost(uint32, required, tag = "1")]
    pub ending_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub qualified_id: Vec<u32>,
}

impl crate::packet::Required for Cs27008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27010 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27012 {
    #[prost(message, repeated, tag = "1")]
    pub plans: Vec<ChildPlanCell>,
}

impl crate::packet::Required for Cs27012 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27014 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27016 {
    #[prost(uint32, required, tag = "1")]
    pub eventid: u32,
}

impl crate::packet::Required for Cs27016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27019 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs27019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27023 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub system: u32,
}

impl crate::packet::Required for Cs27023 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27027 {
    #[prost(uint32, required, tag = "1")]
    pub spec_events_id: u32,
}

impl crate::packet::Required for Cs27027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27029 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27029 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27031 {
    #[prost(string, required, tag = "1")]
    pub name: String,
}

impl crate::packet::Required for Cs27031 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27033 {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub goods: Vec<ChildShopGoods>,
}

impl crate::packet::Required for Cs27033 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27035 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27035 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27037 {
    #[prost(uint32, required, tag = "1")]
    pub type_1: u32,
    #[prost(message, repeated, tag = "2")]
    pub progresses: Vec<ChildProgress>,
}

impl crate::packet::Required for Cs27037 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27039 {
    #[prost(uint32, required, tag = "1")]
    pub attr_id: u32,
}

impl crate::packet::Required for Cs27039 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27041 {
    #[prost(uint32, required, tag = "1")]
    pub ending_id: u32,
}

impl crate::packet::Required for Cs27041 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27043 {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
}

impl crate::packet::Required for Cs27043 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27045 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27045 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27047 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs27047 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs27049 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub ids: u32,
}

impl crate::packet::Required for Cs27049 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28001 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
}

impl crate::packet::Required for Cs28001 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28003 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
    #[prost(uint32, required, tag = "2")]
    pub trigger_id: u32,
}

impl crate::packet::Required for Cs28003 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28005 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
}

impl crate::packet::Required for Cs28005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28007 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub furnitures: Vec<ApartmentFurniture>,
}

impl crate::packet::Required for Cs28007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28009 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
    #[prost(message, repeated, tag = "2")]
    pub gifts: Vec<ApartmentGiveGift>,
}

impl crate::packet::Required for Cs28009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28011 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub collection_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub ship_group: u32,
}

impl crate::packet::Required for Cs28011 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28013 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin: u32,
}

impl crate::packet::Required for Cs28013 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28015 {
    #[prost(uint32, required, tag = "1")]
    pub dialog_id: u32,
}

impl crate::packet::Required for Cs28015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28017 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs28017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28019 {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_group: u32,
}

impl crate::packet::Required for Cs28019 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28021 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
}

impl crate::packet::Required for Cs28021 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28023 {
    #[prost(message, repeated, tag = "1")]
    pub event_list: Vec<ApaEventInfo>,
}

impl crate::packet::Required for Cs28023 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28026 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub id_list: Vec<u32>,
}

impl crate::packet::Required for Cs28026 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28028 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "3")]
    pub id: u32,
    #[prost(uint32, required, tag = "4")]
    pub chat_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub value: u32,
}

impl crate::packet::Required for Cs28028 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28030 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub back_id: u32,
}

impl crate::packet::Required for Cs28030 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28032 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
}

impl crate::packet::Required for Cs28032 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28034 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub comm_id: u32,
}

impl crate::packet::Required for Cs28034 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28036 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs28036 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28038 {
    #[prost(uint32, required, tag = "1")]
    pub ship_group: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin_id: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub hidden_parts: Vec<u32>,
}

impl crate::packet::Required for Cs28038 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs28090 {
    #[prost(uint32, required, tag = "1")]
    pub track_typ: u32,
    #[prost(int32, repeated, tag = "2", packed = "false")]
    pub int_args: Vec<i32>,
    #[prost(string, repeated, tag = "3", packed = "false")]
    pub str_args: Vec<String>,
}

impl crate::packet::Required for Cs28090 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29001 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29001 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29003 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29005 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ending_id: u32,
}

impl crate::packet::Required for Cs29005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29007 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub difficulty: u32,
}

impl crate::packet::Required for Cs29007 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29009 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
}

impl crate::packet::Required for Cs29009 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29011 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29013 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub rank: u32,
}

impl crate::packet::Required for Cs29013 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29015 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29017 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub chat_id: u32,
}

impl crate::packet::Required for Cs29017 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29019 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29021 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub talent: u32,
}

impl crate::packet::Required for Cs29021 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29023 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub talent: u32,
}

impl crate::packet::Required for Cs29023 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29025 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29025 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29027 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29030 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub branch: Option<u32>,
}

impl crate::packet::Required for Cs29030 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29032 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29032 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29040 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub plans: Vec<Kvdata>,
}

impl crate::packet::Required for Cs29040 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29042 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29042 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29044 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub plan_ids: Vec<u32>,
}

impl crate::packet::Required for Cs29044 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29046 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29046 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29048 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29048 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29050 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29050 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29060 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29060 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29062 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub work_id: u32,
}

impl crate::packet::Required for Cs29062 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29064 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub event: u32,
}

impl crate::packet::Required for Cs29064 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29066 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub shop: u32,
    #[prost(uint32, required, tag = "3")]
    pub num: u32,
}

impl crate::packet::Required for Cs29066 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29068 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub character: u32,
}

impl crate::packet::Required for Cs29068 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29070 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub work_id: u32,
}

impl crate::packet::Required for Cs29070 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29072 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29072 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29090 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29090 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29092 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub difficulty: u32,
}

impl crate::packet::Required for Cs29092 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29101 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29101 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29103 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub index: u32,
}

impl crate::packet::Required for Cs29103 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29105 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub index: u32,
}

impl crate::packet::Required for Cs29105 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29107 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29107 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29120 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub tarot_id: u32,
}

impl crate::packet::Required for Cs29120 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29122 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub affixid: u32,
}

impl crate::packet::Required for Cs29122 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29124 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29124 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs29126 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs29126 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30002 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub index_begin: u32,
    #[prost(uint32, required, tag = "3")]
    pub index_end: u32,
}

impl crate::packet::Required for Cs30002 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30004 {
    #[prost(uint32, required, tag = "1")]
    pub index_begin: u32,
    #[prost(uint32, required, tag = "2")]
    pub index_end: u32,
}

impl crate::packet::Required for Cs30004 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30006 {
    #[prost(uint32, required, tag = "1")]
    pub cmd: u32,
    #[prost(message, repeated, tag = "2")]
    pub match_list: Vec<MatchExpression>,
}

impl crate::packet::Required for Cs30006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30008 {
    #[prost(uint32, required, tag = "1")]
    pub mail_id: u32,
}

impl crate::packet::Required for Cs30008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30010 {
    #[prost(uint32, required, tag = "1")]
    pub arg: u32,
}

impl crate::packet::Required for Cs30010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30012 {
    #[prost(uint32, required, tag = "1")]
    pub oil: u32,
    #[prost(uint32, required, tag = "2")]
    pub gold: u32,
}

impl crate::packet::Required for Cs30012 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30014 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub id_list: Vec<u32>,
}

impl crate::packet::Required for Cs30014 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30016 {
    #[prost(uint32, required, tag = "1")]
    pub item_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub groupid: u32,
}

impl crate::packet::Required for Cs30016 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30018 {
    #[prost(uint32, required, tag = "1")]
    pub item_id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub year: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub groupid: Option<u32>,
}

impl crate::packet::Required for Cs30018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30102 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs30102 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs30104 {
    #[prost(uint32, required, tag = "1")]
    pub reward_id: u32,
}

impl crate::packet::Required for Cs30104 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33000 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs33000 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33101 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub enter_map_id: u32,
    #[prost(message, repeated, tag = "3")]
    pub elite_fleet_list: Vec<Elitefleetinfo>,
    #[prost(uint32, required, tag = "4")]
    pub camp: u32,
}

impl crate::packet::Required for Cs33101 {
    const REQUIRED: &'static [u32] = &[1, 2, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33103 {
    #[prost(uint32, required, tag = "1")]
    pub act: u32,
    #[prost(uint32, required, tag = "2")]
    pub group_id: u32,
    #[prost(uint32, optional, tag = "3")]
    pub act_arg_1: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub act_arg_2: Option<u32>,
    #[prost(message, repeated, tag = "5")]
    pub pos_list: Vec<Chaptercellpos>,
}

impl crate::packet::Required for Cs33103 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33106 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs33106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33108 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs33108 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33110 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub data: u32,
}

impl crate::packet::Required for Cs33110 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33112 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs33112 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33205 {
    #[prost(uint32, required, tag = "1")]
    pub task_id: u32,
}

impl crate::packet::Required for Cs33205 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33207 {
    #[prost(uint32, required, tag = "1")]
    pub task_id: u32,
}

impl crate::packet::Required for Cs33207 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33301 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub arg: Vec<u32>,
}

impl crate::packet::Required for Cs33301 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33401 {
    #[prost(uint32, required, tag = "1")]
    pub map_id: u32,
}

impl crate::packet::Required for Cs33401 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33403 {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub shop_type: u32,
    #[prost(uint32, required, tag = "3")]
    pub count: u32,
}

impl crate::packet::Required for Cs33403 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33405 {
    #[prost(message, repeated, tag = "1")]
    pub fleet_list: Vec<FleetChange>,
}

impl crate::packet::Required for Cs33405 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33407 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ship_list: Vec<u32>,
}

impl crate::packet::Required for Cs33407 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33409 {
    #[prost(message, repeated, tag = "1")]
    pub elite_fleet_list: Vec<Elitefleetinfo>,
}

impl crate::packet::Required for Cs33409 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33413 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs33413 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33415 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub task_list: Vec<u32>,
}

impl crate::packet::Required for Cs33415 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33509 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs33509 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33602 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<WorldtargetFetch>,
}

impl crate::packet::Required for Cs33602 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34001 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub group_id: Vec<u32>,
}

impl crate::packet::Required for Cs34001 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34003 {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub target_pt: u32,
}

impl crate::packet::Required for Cs34003 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34501 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs34501 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34503 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub user_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs34503 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34505 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
}

impl crate::packet::Required for Cs34505 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34509 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs34509 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34511 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
}

impl crate::packet::Required for Cs34511 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34513 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs34513 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34515 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub last_time: Option<u32>,
}

impl crate::packet::Required for Cs34515 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34517 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub boss_id: Vec<u32>,
}

impl crate::packet::Required for Cs34517 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34519 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub user_id: u32,
}

impl crate::packet::Required for Cs34519 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34521 {
    #[prost(uint32, required, tag = "1")]
    pub template_id: u32,
}

impl crate::packet::Required for Cs34521 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34523 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
}

impl crate::packet::Required for Cs34523 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34525 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
}

impl crate::packet::Required for Cs34525 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs34527 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
}

impl crate::packet::Required for Cs34527 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs40001 {
    #[prost(uint32, required, tag = "1")]
    pub system: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_id_list: Vec<u32>,
    #[prost(uint32, required, tag = "3")]
    pub data: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub data2: Vec<u32>,
    #[prost(message, repeated, tag = "5")]
    pub other_ship_id_list: Vec<Othershipid>,
}

impl crate::packet::Required for Cs40001 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs40003 {
    #[prost(uint32, required, tag = "1")]
    pub system: u32,
    #[prost(uint32, required, tag = "2")]
    pub data: u32,
    #[prost(uint32, required, tag = "3")]
    pub key: u32,
    #[prost(uint32, optional, tag = "4")]
    pub score: Option<u32>,
    #[prost(message, repeated, tag = "5")]
    pub statistics: Vec<Statisticsinfo>,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub kill_id_list: Vec<u32>,
    #[prost(uint32, required, tag = "7")]
    pub total_time: u32,
    #[prost(uint32, required, tag = "8")]
    pub bot_percentage: u32,
    #[prost(uint32, required, tag = "9")]
    pub extra_param: u32,
    #[prost(string, optional, tag = "10")]
    pub file_check: Option<String>,
    #[prost(uint32, optional, tag = "11")]
    pub boss_hp: Option<u32>,
    #[prost(message, repeated, tag = "12")]
    pub enemy_info: Vec<Enemyinfo>,
    #[prost(uint32, repeated, tag = "13", packed = "false")]
    pub data2: Vec<u32>,
    #[prost(uint32, repeated, tag = "14", packed = "false")]
    pub commander_id_list: Vec<u32>,
    #[prost(message, repeated, tag = "15")]
    pub otherstatistics: Vec<Statisticsinfo>,
    #[prost(uint32, required, tag = "16")]
    pub auto_before: u32,
    #[prost(uint32, required, tag = "17")]
    pub auto_switch_time: u32,
    #[prost(uint32, required, tag = "18")]
    pub auto_after: u32,
}

impl crate::packet::Required for Cs40003 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 7, 8, 9, 16, 17, 18];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs40005 {
    #[prost(uint32, required, tag = "1")]
    pub system: u32,
}

impl crate::packet::Required for Cs40005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs40007 {
    #[prost(uint32, required, tag = "1")]
    pub system: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(uint32, required, tag = "3")]
    pub cnt: u32,
}

impl crate::packet::Required for Cs40007 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50001 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(string, required, tag = "2")]
    pub keyword: String,
}

impl crate::packet::Required for Cs50001 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50003 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub content: String,
}

impl crate::packet::Required for Cs50003 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50006 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs50006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50008 {
    #[prost(message, required, tag = "1")]
    pub player: FriendInfo,
}

impl crate::packet::Required for Sc50008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50009 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs50009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50011 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs50011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50014 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs50014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50016 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs50016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50018 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub user_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs50018 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50102 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(string, required, tag = "2")]
    pub content: String,
}

impl crate::packet::Required for Cs50102 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50105 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub content: String,
}

impl crate::packet::Required for Cs50105 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50107 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs50107 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50109 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs50109 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50111 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub info: String,
    #[prost(string, required, tag = "3")]
    pub content: String,
}

impl crate::packet::Required for Cs50111 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs50113 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
}

impl crate::packet::Required for Cs50113 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60001 {
    #[prost(uint32, required, tag = "1")]
    pub faction: u32,
    #[prost(uint32, required, tag = "2")]
    pub policy: u32,
    #[prost(string, required, tag = "3")]
    pub name: String,
    #[prost(string, required, tag = "4")]
    pub manifesto: String,
}

impl crate::packet::Required for Cs60001 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60003 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs60003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60005 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub content: String,
}

impl crate::packet::Required for Cs60005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60007 {
    #[prost(string, required, tag = "1")]
    pub chat: String,
}

impl crate::packet::Required for Cs60007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60010 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs60010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60012 {
    #[prost(uint32, required, tag = "1")]
    pub player_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub duty_id: u32,
}

impl crate::packet::Required for Cs60012 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60014 {
    #[prost(uint32, required, tag = "1")]
    pub player_id: u32,
}

impl crate::packet::Required for Cs60014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60016 {
    #[prost(uint32, required, tag = "1")]
    pub player_id: u32,
}

impl crate::packet::Required for Cs60016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60018 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs60018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60020 {
    #[prost(uint32, required, tag = "1")]
    pub player_id: u32,
}

impl crate::packet::Required for Cs60020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60022 {
    #[prost(uint32, required, tag = "1")]
    pub player_id: u32,
}

impl crate::packet::Required for Cs60022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60024 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs60024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60026 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, optional, tag = "2")]
    pub int: Option<u32>,
    #[prost(string, optional, tag = "3")]
    pub str: Option<String>,
}

impl crate::packet::Required for Cs60026 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60028 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(string, required, tag = "2")]
    pub keyword: String,
}

impl crate::packet::Required for Cs60028 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60033 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs60033 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60035 {
    #[prost(uint32, required, tag = "1")]
    pub goodsid: u32,
    #[prost(uint32, required, tag = "2")]
    pub index: u32,
    #[prost(message, repeated, tag = "3")]
    pub selected: Vec<GuildShopInfo>,
}

impl crate::packet::Required for Cs60035 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60037 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs60037 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60100 {
    #[prost(uint32, required, tag = "1")]
    pub count: u32,
}

impl crate::packet::Required for Cs60100 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs60102 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs60102 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61001 {
    #[prost(uint32, required, tag = "1")]
    pub chapter_id: u32,
}

impl crate::packet::Required for Cs61001 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61003 {
    #[prost(message, repeated, tag = "1")]
    pub ship_ids: Vec<ShipidPos>,
}

impl crate::packet::Required for Cs61003 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61005 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61007 {
    #[prost(uint32, required, tag = "1")]
    pub event_tid: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_ids: Vec<u32>,
}

impl crate::packet::Required for Cs61007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61009 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61011 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61013 {
    #[prost(message, repeated, tag = "1")]
    pub fleet: Vec<Bosseventfleet>,
}

impl crate::packet::Required for Cs61013 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61015 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61017 {
    #[prost(uint32, required, tag = "1")]
    pub index: u32,
}

impl crate::packet::Required for Cs61017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61019 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ids: Vec<u32>,
}

impl crate::packet::Required for Cs61019 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61023 {
    #[prost(uint32, required, tag = "1")]
    pub event_tid: u32,
}

impl crate::packet::Required for Cs61023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61025 {
    #[prost(message, repeated, tag = "1")]
    pub perf: Vec<EventPerformance>,
}

impl crate::packet::Required for Cs61025 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61027 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61029 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61029 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61031 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61031 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61033 {
    #[prost(uint32, required, tag = "1")]
    pub recommend_uid: u32,
    #[prost(uint32, required, tag = "2")]
    pub recommend_shipid: u32,
    #[prost(uint32, required, tag = "3")]
    pub cmd: u32,
}

impl crate::packet::Required for Cs61033 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61035 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs61035 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs61037 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs61037 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62002 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs62002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62007 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs62007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62009 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs62009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62011 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs62011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62013 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs62013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62015 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs62015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62020 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs62020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62022 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs62022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62024 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs62024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62029 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs62029 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs62100 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs62100 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63001 {
    #[prost(uint32, required, tag = "1")]
    pub tech_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub refresh_id: u32,
}

impl crate::packet::Required for Cs63001 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63003 {
    #[prost(uint32, required, tag = "1")]
    pub tech_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub refresh_id: u32,
}

impl crate::packet::Required for Cs63003 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63005 {
    #[prost(uint32, required, tag = "1")]
    pub tech_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub refresh_id: u32,
}

impl crate::packet::Required for Cs63005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63007 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs63007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63009 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub target: u32,
}

impl crate::packet::Required for Cs63009 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63011 {
    #[prost(uint32, required, tag = "1")]
    pub version: u32,
    #[prost(uint32, required, tag = "2")]
    pub target: u32,
}

impl crate::packet::Required for Cs63011 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63013 {
    #[prost(uint32, required, tag = "1")]
    pub tech_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub refresh_id: u32,
}

impl crate::packet::Required for Cs63013 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63015 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs63015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63200 {
    #[prost(uint32, required, tag = "1")]
    pub blueprint_id: u32,
}

impl crate::packet::Required for Cs63200 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63202 {
    #[prost(uint32, required, tag = "1")]
    pub blueprint_id: u32,
}

impl crate::packet::Required for Cs63202 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63204 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Cs63204 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63206 {
    #[prost(uint32, required, tag = "1")]
    pub blueprint_id: u32,
}

impl crate::packet::Required for Cs63206 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63208 {
    #[prost(uint32, required, tag = "1")]
    pub blueprint_id: u32,
}

impl crate::packet::Required for Cs63208 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63210 {
    #[prost(uint32, required, tag = "1")]
    pub blueprintid: u32,
    #[prost(uint32, required, tag = "2")]
    pub itemid: u32,
    #[prost(uint32, required, tag = "3")]
    pub number: u32,
    #[prost(uint32, required, tag = "4")]
    pub task_id: u32,
}

impl crate::packet::Required for Cs63210 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63212 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Cs63212 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63214 {
    #[prost(uint32, required, tag = "1")]
    pub group: u32,
    #[prost(uint32, required, tag = "2")]
    pub itemid: u32,
}

impl crate::packet::Required for Cs63214 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63301 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub repair_id: u32,
}

impl crate::packet::Required for Cs63301 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63303 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs63303 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63305 {
    #[prost(uint32, required, tag = "1")]
    pub meta_id: u32,
}

impl crate::packet::Required for Cs63305 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63307 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skill_id: u32,
}

impl crate::packet::Required for Cs63307 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63309 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skill_id: u32,
}

impl crate::packet::Required for Cs63309 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63311 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skill_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub index: u32,
}

impl crate::packet::Required for Cs63311 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63313 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
}

impl crate::packet::Required for Cs63313 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63317 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs63317 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs63319 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skill_id: u32,
    #[prost(message, repeated, tag = "3")]
    pub books: Vec<ItemInfo>,
}

impl crate::packet::Required for Cs63319 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs64001 {
    #[prost(uint32, required, tag = "1")]
    pub tech_group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub tech_id: u32,
}

impl crate::packet::Required for Cs64001 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs64003 {
    #[prost(uint32, required, tag = "1")]
    pub tech_group_id: u32,
}

impl crate::packet::Required for Cs64003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs64005 {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub tech_id: u32,
}

impl crate::packet::Required for Cs64005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs64007 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs64007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs64009 {
    #[prost(message, repeated, tag = "1")]
    pub techset_list: Vec<Techset>,
}

impl crate::packet::Required for Cs64009 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs64990 {
    #[prost(uint32, required, tag = "1")]
    pub test: u32,
}

impl crate::packet::Required for Cs64990 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs70001 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub attr_list: Vec<u32>,
}

impl crate::packet::Required for Cs70001 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs70003 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs70003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs70005 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs70005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Currentchapterinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(message, repeated, tag = "3")]
    pub cell_list: Vec<Chaptercellinfo>,
    #[prost(message, repeated, tag = "4")]
    pub main_group_list: Vec<Groupinchapter>,
    #[prost(message, repeated, tag = "5")]
    pub ai_list: Vec<Chaptercellinfo>,
    #[prost(message, repeated, tag = "6")]
    pub escort_list: Vec<Chaptercellinfo>,
    #[prost(uint32, required, tag = "7")]
    pub round: u32,
    #[prost(uint32, optional, tag = "8")]
    pub is_submarine_auto_attack: Option<u32>,
    #[prost(uint32, repeated, tag = "9", packed = "false")]
    pub operation_buff: Vec<u32>,
    #[prost(uint32, optional, tag = "10")]
    pub model_act_count: Option<u32>,
    #[prost(uint32, repeated, tag = "11", packed = "false")]
    pub buff_list: Vec<u32>,
    #[prost(uint32, optional, tag = "12")]
    pub loop_flag: Option<u32>,
    #[prost(uint32, repeated, tag = "13", packed = "false")]
    pub extra_flag_list: Vec<u32>,
    #[prost(message, repeated, tag = "14")]
    pub cell_flag_list: Vec<Cellflag>,
    #[prost(uint32, required, tag = "15")]
    pub chapter_hp: u32,
    #[prost(message, repeated, tag = "16")]
    pub chapter_strategy_list: Vec<Strategyinfo>,
    #[prost(uint32, required, tag = "17")]
    pub kill_count: u32,
    #[prost(uint32, required, tag = "18")]
    pub init_ship_count: u32,
    #[prost(uint32, required, tag = "19")]
    pub continuous_kill_count: u32,
    #[prost(message, repeated, tag = "20")]
    pub battle_statistics: Vec<Strategyinfo>,
    #[prost(message, repeated, tag = "21")]
    pub fleet_duties: Vec<Fleetdutykeyvaluepair>,
    #[prost(uint32, required, tag = "22")]
    pub move_step_count: u32,
    #[prost(message, repeated, tag = "23")]
    pub submarine_group_list: Vec<Groupinchapter>,
    #[prost(message, repeated, tag = "24")]
    pub support_group_list: Vec<Groupinchapter>,
    #[prost(uint32, required, tag = "25")]
    pub start_time: u32,
}

impl crate::packet::Required for Currentchapterinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 7, 15, 17, 18, 19, 22, 25];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct CurrentOperation {
    #[prost(uint32, required, tag = "1")]
    pub operation_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub start_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub base_events: Vec<EventBase>,
    #[prost(message, optional, tag = "4")]
    pub boss_event: Option<EventBoss>,
    #[prost(message, repeated, tag = "5")]
    pub perfs: Vec<EventPerformance>,
    #[prost(message, repeated, tag = "6")]
    pub formation_time: Vec<Keyvalue>,
    #[prost(message, repeated, tag = "7")]
    pub completed_events: Vec<EventBaseCompleted>,
    #[prost(uint32, required, tag = "8")]
    pub daily_count: u32,
    #[prost(message, repeated, tag = "9")]
    pub fleets: Vec<Bosseventfleet>,
    #[prost(uint32, required, tag = "10")]
    pub join_times: u32,
    #[prost(uint32, required, tag = "11")]
    pub is_participant: u32,
}

impl crate::packet::Required for CurrentOperation {
    const REQUIRED: &'static [u32] = &[1, 2, 8, 10, 11];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct DetailInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub title: u32,
    #[prost(uint32, required, tag = "4")]
    pub lv: u32,
    #[prost(uint32, required, tag = "5")]
    pub ship_count: u32,
    #[prost(uint32, required, tag = "6")]
    pub collection_count: u32,
    #[prost(uint32, required, tag = "7")]
    pub pvp_attack_count: u32,
    #[prost(uint32, required, tag = "8")]
    pub pvp_win_count: u32,
    #[prost(uint32, required, tag = "9")]
    pub collect_attack_count: u32,
    #[prost(uint32, required, tag = "10")]
    pub attack_count: u32,
    #[prost(uint32, required, tag = "11")]
    pub win_count: u32,
    #[prost(string, required, tag = "12")]
    pub adv: String,
    #[prost(uint32, required, tag = "13")]
    pub online: u32,
    #[prost(uint32, required, tag = "14")]
    pub pre_online_time: u32,
    #[prost(uint32, required, tag = "15")]
    pub score: u32,
    #[prost(uint32, repeated, tag = "16", packed = "false")]
    pub medal_id: Vec<u32>,
    #[prost(message, optional, tag = "17")]
    pub display: Option<Displayinfo>,
}

impl crate::packet::Required for DetailInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct DiscussInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub good_count: u32,
    #[prost(string, required, tag = "3")]
    pub nick_name: String,
    #[prost(string, required, tag = "4")]
    pub context: String,
    #[prost(uint32, required, tag = "5")]
    pub bad_count: u32,
}

impl crate::packet::Required for DiscussInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Displayinfo {
    #[prost(uint32, required, tag = "1")]
    pub icon: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin: u32,
    #[prost(uint32, required, tag = "3")]
    pub icon_frame: u32,
    #[prost(uint32, required, tag = "4")]
    pub chat_frame: u32,
    #[prost(uint32, required, tag = "5")]
    pub icon_theme: u32,
    #[prost(uint32, required, tag = "6")]
    pub marry_flag: u32,
    #[prost(uint32, required, tag = "7")]
    pub transform_flag: u32,
}

impl crate::packet::Required for Displayinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Dormtheme {
    #[prost(string, required, tag = "1")]
    pub id: String,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(message, repeated, tag = "3")]
    pub furniture_put_list: Vec<Furnitureputinfo>,
    #[prost(uint32, required, tag = "4")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub pos: u32,
    #[prost(uint32, required, tag = "6")]
    pub like_count: u32,
    #[prost(uint32, required, tag = "7")]
    pub fav_count: u32,
    #[prost(uint32, required, tag = "8")]
    pub upload_time: u32,
    #[prost(string, required, tag = "9")]
    pub icon_image_md5: String,
    #[prost(string, required, tag = "10")]
    pub image_md5: String,
}

impl crate::packet::Required for Dormtheme {
    const REQUIRED: &'static [u32] = &[1, 2, 4, 5, 6, 7, 8, 9, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct DormthemeProfile {
    #[prost(string, required, tag = "1")]
    pub id: String,
    #[prost(uint32, required, tag = "2")]
    pub upload_time: u32,
}

impl crate::packet::Required for DormthemeProfile {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Dropinfo {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(uint32, required, tag = "3")]
    pub number: u32,
}

impl crate::packet::Required for Dropinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Dropperformance {
    #[prost(uint32, required, tag = "1")]
    pub enemy_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub resource_num: u32,
    #[prost(uint32, required, tag = "3")]
    pub other_num: u32,
}

impl crate::packet::Required for Dropperformance {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct DrNumber {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub number: u32,
}

impl crate::packet::Required for DrNumber {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Elitefleetinfo {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ship_id_list: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub commanders: Vec<Commandersinfo>,
}

impl crate::packet::Required for Elitefleetinfo {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Enemyinfo {
    #[prost(uint32, required, tag = "1")]
    pub enemy_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub damage_taken: u32,
    #[prost(uint32, required, tag = "3")]
    pub total_hp: u32,
}

impl crate::packet::Required for Enemyinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EqcodeShareInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub eqcode: String,
    #[prost(uint32, required, tag = "3")]
    pub like: u32,
    #[prost(uint32, required, tag = "4")]
    pub eval_point: u32,
    #[prost(uint32, required, tag = "5")]
    pub state: u32,
}

impl crate::packet::Required for EqcodeShareInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Equipinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Equipinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Equipskininfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Equipskininfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EquipskinInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin_id: u32,
}

impl crate::packet::Required for EquipskinInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EscortInfo {
    #[prost(uint32, required, tag = "1")]
    pub line_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub award_timestamp: u32,
    #[prost(uint32, required, tag = "3")]
    pub flash_timestamp: u32,
    #[prost(message, repeated, tag = "4")]
    pub map: Vec<EscortPos>,
}

impl crate::packet::Required for EscortInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EscortPos {
    #[prost(uint32, required, tag = "1")]
    pub map_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub chapter_id: u32,
}

impl crate::packet::Required for EscortPos {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EventBase {
    #[prost(uint32, required, tag = "1")]
    pub event_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub position: u32,
    #[prost(uint32, required, tag = "3")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub complete_time: u32,
    #[prost(message, repeated, tag = "5")]
    pub shipinevent: Vec<ShipInEvent>,
    #[prost(message, repeated, tag = "6")]
    pub attr_acc_list: Vec<Keyvalue>,
    #[prost(message, repeated, tag = "7")]
    pub attr_count_list: Vec<Keyvalue>,
    #[prost(message, repeated, tag = "8")]
    pub eventnodes: Vec<EventNode>,
    #[prost(uint32, required, tag = "9")]
    pub efficiency: u32,
    #[prost(message, repeated, tag = "10")]
    pub personship: Vec<PersonShipInPage>,
}

impl crate::packet::Required for EventBase {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 9];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EventBaseCompleted {
    #[prost(uint32, required, tag = "1")]
    pub event_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub position: u32,
}

impl crate::packet::Required for EventBaseCompleted {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EventBoss {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub damage: u32,
    #[prost(uint32, required, tag = "3")]
    pub hp: u32,
}

impl crate::packet::Required for EventBoss {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EventNode {
    #[prost(uint32, required, tag = "1")]
    pub position: u32,
    #[prost(uint32, required, tag = "2")]
    pub node_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub status: u32,
}

impl crate::packet::Required for EventNode {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct EventPerformance {
    #[prost(uint32, required, tag = "1")]
    pub event_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub index: u32,
}

impl crate::packet::Required for EventPerformance {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ExpeditionDailyCount {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for ExpeditionDailyCount {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct FinishTask {
    #[prost(uint32, required, tag = "1")]
    pub skill_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub task_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub finish_cnt: u32,
}

impl crate::packet::Required for FinishTask {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Fleetdutykeyvaluepair {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
}

impl crate::packet::Required for Fleetdutykeyvaluepair {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Fleetinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_list: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub commanders: Vec<Commandersinfo>,
}

impl crate::packet::Required for Fleetinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Fleettech {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub effect_tech_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub study_tech_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub study_finish_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub rewarded_tech: u32,
}

impl crate::packet::Required for Fleettech {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct FleetChange {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_id: Vec<u32>,
}

impl crate::packet::Required for FleetChange {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct FleetGroupinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub ship_list: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub commanders: Vec<Commandersinfo>,
}

impl crate::packet::Required for FleetGroupinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct FleetInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub main_team: Vec<TeamInfo>,
    #[prost(message, repeated, tag = "3")]
    pub submarine_team: Vec<TeamInfo>,
    #[prost(message, repeated, tag = "4")]
    pub support_team: Vec<TeamInfo>,
}

impl crate::packet::Required for FleetInfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Friendscore {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub score: u32,
    #[prost(message, required, tag = "4")]
    pub display: Displayinfo,
    #[prost(uint32, required, tag = "5")]
    pub time_data: u32,
}

impl crate::packet::Required for Friendscore {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct FriendCircleInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(uint32, required, tag = "3")]
    pub read_flag: u32,
    #[prost(uint32, required, tag = "4")]
    pub good_flag: u32,
    #[prost(message, repeated, tag = "5")]
    pub reply_list: Vec<ReplyFriend>,
    #[prost(uint32, required, tag = "6")]
    pub exit_time: u32,
}

impl crate::packet::Required for FriendCircleInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct FriendInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub lv: u32,
    #[prost(string, required, tag = "4")]
    pub adv: String,
    #[prost(uint32, required, tag = "5")]
    pub online: u32,
    #[prost(uint32, required, tag = "6")]
    pub pre_online_time: u32,
    #[prost(message, optional, tag = "7")]
    pub display: Option<Displayinfo>,
}

impl crate::packet::Required for FriendInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Furfloorputinfo {
    #[prost(uint32, required, tag = "1")]
    pub floor: u32,
    #[prost(message, repeated, tag = "2")]
    pub furniture_put_list: Vec<Furnitureputinfo>,
}

impl crate::packet::Required for Furfloorputinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Furnitureinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, optional, tag = "3")]
    pub get_time: Option<u32>,
}

impl crate::packet::Required for Furnitureinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Furnitureputinfo {
    #[prost(string, required, tag = "1")]
    pub id: String,
    #[prost(uint32, required, tag = "2")]
    pub x: u32,
    #[prost(uint32, required, tag = "3")]
    pub y: u32,
    #[prost(uint32, required, tag = "4")]
    pub dir: u32,
    #[prost(message, repeated, tag = "5")]
    pub child: Vec<Childinfo>,
    #[prost(uint64, required, tag = "6")]
    pub parent: u64,
    #[prost(uint32, required, tag = "7")]
    pub ship_id: u32,
}

impl crate::packet::Required for Furnitureputinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Gameroom {
    #[prost(uint32, required, tag = "1")]
    pub roomid: u32,
    #[prost(uint32, required, tag = "2")]
    pub max_score: u32,
}

impl crate::packet::Required for Gameroom {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GoodsInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, required, tag = "3")]
    pub index: u32,
}

impl crate::packet::Required for GoodsInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Groupcmdcollection {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(message, required, tag = "2")]
    pub cmd_collection: Cmdcollection,
}

impl crate::packet::Required for Groupcmdcollection {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Groupinchapter {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub ship_list: Vec<Shipinchapter>,
    #[prost(message, required, tag = "3")]
    pub pos: Chaptercellpos,
    #[prost(uint32, required, tag = "4")]
    pub loss_flag: u32,
    #[prost(message, repeated, tag = "5")]
    pub box_strategy_list: Vec<Strategyinfo>,
    #[prost(message, repeated, tag = "6")]
    pub ship_strategy_list: Vec<Strategyinfo>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub strategy_ids: Vec<u32>,
    #[prost(uint32, required, tag = "8")]
    pub bullet: u32,
    #[prost(message, required, tag = "9")]
    pub start_pos: Chaptercellpos,
    #[prost(uint32, repeated, tag = "10", packed = "false")]
    pub attach_list: Vec<u32>,
    #[prost(uint32, required, tag = "11")]
    pub damage_level: u32,
    #[prost(message, repeated, tag = "12")]
    pub buff_list: Vec<BuffInfo>,
    #[prost(message, repeated, tag = "13")]
    pub commander_list: Vec<Commandersinfo>,
    #[prost(uint32, required, tag = "14")]
    pub kill_count: u32,
    #[prost(message, optional, tag = "15")]
    pub cmd_collection: Option<Cmdcollection>,
    #[prost(uint32, required, tag = "16")]
    pub bullet_max: u32,
}

impl crate::packet::Required for Groupinchapter {
    const REQUIRED: &'static [u32] = &[1, 3, 4, 8, 9, 11, 14, 16];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Groupinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_list: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub commanders: Vec<Commandersinfo>,
}

impl crate::packet::Required for Groupinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Groupinfoinchallenge {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub ships: Vec<Shipinchallenge>,
    #[prost(message, repeated, tag = "3")]
    pub commanders: Vec<Commanderinchallenge>,
}

impl crate::packet::Required for Groupinfoinchallenge {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Groupinfoupdate {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub buff_list: Vec<BuffInfo>,
}

impl crate::packet::Required for Groupinfoupdate {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GuideChat {
    #[prost(message, required, tag = "1")]
    pub player: PlayerInfo,
    #[prost(string, required, tag = "2")]
    pub content: String,
    #[prost(uint32, required, tag = "3")]
    pub time: u32,
}

impl crate::packet::Required for GuideChat {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GuildBaseInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub policy: u32,
    #[prost(uint32, required, tag = "3")]
    pub faction: u32,
    #[prost(string, required, tag = "4")]
    pub name: String,
    #[prost(uint32, required, tag = "5")]
    pub level: u32,
    #[prost(string, required, tag = "6")]
    pub announce: String,
    #[prost(string, required, tag = "7")]
    pub manifesto: String,
    #[prost(uint32, required, tag = "8")]
    pub exp: u32,
    #[prost(uint32, required, tag = "9")]
    pub member_count: u32,
    #[prost(uint32, required, tag = "10")]
    pub change_faction_cd: u32,
    #[prost(uint32, required, tag = "11")]
    pub kick_leader_cd: u32,
}

impl crate::packet::Required for GuildBaseInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GuildExpansionInfo {
    #[prost(uint32, required, tag = "1")]
    pub capital: u32,
    #[prost(message, required, tag = "2")]
    pub this_weekly_tasks: WeeklyTask,
    #[prost(uint32, required, tag = "3")]
    pub benefit_finish_time: u32,
    #[prost(message, repeated, tag = "4")]
    pub technologys: Vec<GuildTechnology>,
    #[prost(uint32, required, tag = "5")]
    pub retreat_cnt: u32,
    #[prost(uint32, required, tag = "6")]
    pub tech_cancel_cnt: u32,
    #[prost(uint32, required, tag = "7")]
    pub last_benefit_finish_time: u32,
    #[prost(uint32, required, tag = "8")]
    pub active_event_cnt: u32,
}

impl crate::packet::Required for GuildExpansionInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5, 6, 7, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GuildInfo {
    #[prost(message, required, tag = "1")]
    pub base: GuildBaseInfo,
    #[prost(message, repeated, tag = "2")]
    pub member: Vec<MemberInfo>,
    #[prost(message, repeated, tag = "3")]
    pub log: Vec<LogInfo>,
    #[prost(message, required, tag = "4")]
    pub guild_ex: GuildExpansionInfo,
}

impl crate::packet::Required for GuildInfo {
    const REQUIRED: &'static [u32] = &[1, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GuildShopInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for GuildShopInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GuildSimpleInfo {
    #[prost(message, required, tag = "1")]
    pub base: GuildBaseInfo,
    #[prost(message, required, tag = "2")]
    pub leader: PlayerInfo,
    #[prost(uint32, required, tag = "3")]
    pub tech_seat: u32,
}

impl crate::packet::Required for GuildSimpleInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct GuildTechnology {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
    #[prost(uint32, required, tag = "3")]
    pub progress: u32,
}

impl crate::packet::Required for GuildTechnology {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Hpdropinfo {
    #[prost(uint32, required, tag = "1")]
    pub hp: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_info: Vec<Dropinfo>,
}

impl crate::packet::Required for Hpdropinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Idtimeinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
}

impl crate::packet::Required for Idtimeinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct InsMessage {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(string, required, tag = "3")]
    pub text: String,
    #[prost(string, optional, tag = "4")]
    pub picture: Option<String>,
    #[prost(message, repeated, tag = "5")]
    pub player_discuss: Vec<InsPlayer>,
    #[prost(message, repeated, tag = "6")]
    pub npc_discuss: Vec<InsNpc>,
    #[prost(message, repeated, tag = "7")]
    pub npc_reply: Vec<InsNpc>,
    #[prost(uint32, required, tag = "8")]
    pub good: u32,
    #[prost(uint32, required, tag = "9")]
    pub is_good: u32,
    #[prost(uint32, required, tag = "10")]
    pub is_read: u32,
    #[prost(string, optional, tag = "11")]
    pub oalist_pic: Option<String>,
}

impl crate::packet::Required for InsMessage {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 8, 9, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct InsNpc {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(string, required, tag = "3")]
    pub text: String,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub npc_reply: Vec<u32>,
}

impl crate::packet::Required for InsNpc {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct InsPlayer {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(string, repeated, tag = "3", packed = "false")]
    pub text_list: Vec<String>,
    #[prost(string, required, tag = "4")]
    pub text: String,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub npc_reply: Vec<u32>,
}

impl crate::packet::Required for InsPlayer {
    const REQUIRED: &'static [u32] = &[1, 2, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Iteminfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Iteminfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Itemmisc {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub data: u32,
}

impl crate::packet::Required for Itemmisc {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ItemInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for ItemInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct JuusChatGroup {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub op_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub read_flag: u32,
    #[prost(message, repeated, tag = "4")]
    pub reply_list: Vec<Keyvalue>,
}

impl crate::packet::Required for JuusChatGroup {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct JuusGroup {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skin_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub favorite: u32,
    #[prost(uint32, required, tag = "4")]
    pub cur_chat_group: u32,
    #[prost(message, repeated, tag = "5")]
    pub chat_group_list: Vec<JuusChatGroup>,
}

impl crate::packet::Required for JuusGroup {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Keyvalue {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
}

impl crate::packet::Required for Keyvalue {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MiniGameKeyValue {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
    #[prost(uint32, optional, tag = "3")]
    pub value2: Option<u32>,
}

impl crate::packet::Required for MiniGameKeyValue {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Keyvaluelist {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(message, repeated, tag = "2")]
    pub value_list: Vec<MiniGameKeyValue>,
}

impl crate::packet::Required for Keyvaluelist {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Kvdata {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
}

impl crate::packet::Required for Kvdata {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Kvdata2 {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub value1: u32,
    #[prost(uint32, required, tag = "3")]
    pub value2: u32,
}

impl crate::packet::Required for Kvdata2 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Landinfo {
    #[prost(message, required, tag = "1")]
    pub pos: Chaptercellpos,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(message, required, tag = "3")]
    pub dir: Chaptercellpos,
    #[prost(uint32, required, tag = "4")]
    pub distance: u32,
}

impl crate::packet::Required for Landinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct LivingareaCover {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub covers: Vec<u32>,
}

impl crate::packet::Required for LivingareaCover {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct LogInfo {
    #[prost(uint32, required, tag = "1")]
    pub cmd: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(uint32, required, tag = "3")]
    pub user_id: u32,
    #[prost(string, required, tag = "4")]
    pub name: String,
    #[prost(uint32, optional, tag = "5")]
    pub arg1: Option<u32>,
}

impl crate::packet::Required for LogInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MailInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub date: u32,
    #[prost(string, required, tag = "3")]
    pub title: String,
    #[prost(string, required, tag = "4")]
    pub content: String,
    #[prost(message, repeated, tag = "5")]
    pub attachment_list: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "6")]
    pub attach_flag: u32,
    #[prost(uint32, required, tag = "7")]
    pub read_flag: u32,
    #[prost(uint32, required, tag = "8")]
    pub imp_flag: u32,
}

impl crate::packet::Required for MailInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6, 7, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MailSimpleInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub date: u32,
    #[prost(string, required, tag = "3")]
    pub title: String,
    #[prost(string, required, tag = "4")]
    pub content: String,
    #[prost(message, repeated, tag = "5")]
    pub attachment_list: Vec<Dropinfo>,
}

impl crate::packet::Required for MailSimpleInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MailTitle {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub title: String,
}

impl crate::packet::Required for MailTitle {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Mapinfo {
    #[prost(message, required, tag = "1")]
    pub id: Worldmapid,
    #[prost(message, repeated, tag = "2")]
    pub cell_list: Vec<Chaptercellinfo>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub state_flag: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub land_list: Vec<Landinfo>,
    #[prost(message, repeated, tag = "5")]
    pub pos_list: Vec<Worldposinfo>,
}

impl crate::packet::Required for Mapinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MatchExpression {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub arg_list: Vec<u32>,
}

impl crate::packet::Required for MatchExpression {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MemberInfo {
    #[prost(uint32, required, tag = "1")]
    pub liveness: u32,
    #[prost(uint32, required, tag = "2")]
    pub duty: u32,
    #[prost(uint32, required, tag = "3")]
    pub id: u32,
    #[prost(string, required, tag = "4")]
    pub name: String,
    #[prost(uint32, required, tag = "5")]
    pub lv: u32,
    #[prost(string, required, tag = "6")]
    pub adv: String,
    #[prost(uint32, required, tag = "7")]
    pub online: u32,
    #[prost(uint32, required, tag = "8")]
    pub pre_online_time: u32,
    #[prost(message, optional, tag = "9")]
    pub display: Option<Displayinfo>,
    #[prost(uint32, required, tag = "12")]
    pub join_time: u32,
}

impl crate::packet::Required for MemberInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 12];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MetaShipInfo {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pt: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub fetch_list: Vec<u32>,
}

impl crate::packet::Required for MetaShipInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MetaSkillSimpleInfo {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
    #[prost(uint32, required, tag = "3")]
    pub skill_id: u32,
    #[prost(message, repeated, tag = "4")]
    pub skill_exp: Vec<SkillExp>,
}

impl crate::packet::Required for MetaSkillSimpleInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Minigamedata {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub datas: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub date1_key_value_list: Vec<Keyvaluelist>,
}

impl crate::packet::Required for Minigamedata {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Minigamehub {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub available_cnt: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub used_cnt: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub ultimate: Option<u32>,
    #[prost(message, repeated, tag = "5")]
    pub maxscores: Vec<Kvdata2>,
}

impl crate::packet::Required for Minigamehub {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct MsgInfo {
    #[prost(uint32, required, tag = "1")]
    pub timestamp: u32,
    #[prost(message, required, tag = "2")]
    pub player: PlayerInfo,
    #[prost(string, required, tag = "3")]
    pub content: String,
}

impl crate::packet::Required for MsgInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Mulkeyvalue {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub value1: u32,
    #[prost(uint32, optional, tag = "3")]
    pub value2: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub value3: Option<u32>,
}

impl crate::packet::Required for Mulkeyvalue {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NavalacademyClass {
    #[prost(uint32, required, tag = "1")]
    pub proficiency: u32,
}

impl crate::packet::Required for NavalacademyClass {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NinjaAdjust {
    #[prost(uint32, required, tag = "1")]
    pub time: u32,
    #[prost(message, required, tag = "2")]
    pub left_hp: NinjaPt,
    #[prost(uint32, required, tag = "3")]
    pub max_level: u32,
}

impl crate::packet::Required for NinjaAdjust {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NinjaInfo {
    #[prost(message, required, tag = "1")]
    pub pt: NinjaPt,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub builds: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub roles: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub recruits: Vec<NinjaRoleRecruit>,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub buffs: Vec<u32>,
    #[prost(uint32, required, tag = "6")]
    pub max_level: u32,
    #[prost(uint32, required, tag = "7")]
    pub cur_level: u32,
    #[prost(uint32, required, tag = "8")]
    pub max_display: u32,
    #[prost(message, required, tag = "9")]
    pub adjust: NinjaAdjust,
    #[prost(message, required, tag = "10")]
    pub summary_pt: NinjaPt,
}

impl crate::packet::Required for NinjaInfo {
    const REQUIRED: &'static [u32] = &[1, 6, 7, 8, 9, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NinjaPt {
    #[prost(uint32, required, tag = "1")]
    pub b: u32,
    #[prost(uint32, required, tag = "2")]
    pub m: u32,
    #[prost(uint32, required, tag = "3")]
    pub k: u32,
}

impl crate::packet::Required for NinjaPt {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NinjaRoleRecruit {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub start_time: u32,
}

impl crate::packet::Required for NinjaRoleRecruit {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct NinjaSummary {
    #[prost(message, required, tag = "1")]
    pub summary_pt: NinjaPt,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
    #[prost(message, required, tag = "3")]
    pub adjust: NinjaAdjust,
}

impl crate::packet::Required for NinjaSummary {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Noticeinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub version: String,
    #[prost(string, required, tag = "3")]
    pub btn_title: String,
    #[prost(string, required, tag = "4")]
    pub title: String,
    #[prost(string, required, tag = "5")]
    pub title_image: String,
    #[prost(string, required, tag = "6")]
    pub time_desc: String,
    #[prost(string, required, tag = "7")]
    pub content: String,
    #[prost(uint32, required, tag = "8")]
    pub tag_type: u32,
    #[prost(uint32, required, tag = "9")]
    pub icon: u32,
    #[prost(string, required, tag = "10")]
    pub track: String,
    #[prost(uint32, required, tag = "11")]
    pub priority: u32,
    #[prost(uint32, required, tag = "12")]
    pub need_level: u32,
}

impl crate::packet::Required for Noticeinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Othershipid {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub user_id: u32,
}

impl crate::packet::Required for Othershipid {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbActivityItem {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbActivityItem {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbActivityMall {
    #[prost(uint32, required, tag = "1")]
    pub level: u32,
    #[prost(uint32, required, tag = "2")]
    pub gold: u32,
    #[prost(uint32, required, tag = "3")]
    pub round: u32,
    #[prost(message, required, tag = "4")]
    pub order: PbOrder,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub story_list: Vec<u32>,
    #[prost(message, repeated, tag = "6")]
    pub employee_list: Vec<PbEmployee>,
    #[prost(message, repeated, tag = "7")]
    pub floor_list: Vec<PbFloor>,
    #[prost(message, optional, tag = "8")]
    pub last_round: Option<PbLastRound>,
}

impl crate::packet::Required for PbActivityMall {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbBookCollect {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub base: u32,
    #[prost(message, repeated, tag = "3")]
    pub lv_list: Vec<PbLvCollect>,
    #[prost(message, repeated, tag = "4")]
    pub star_list: Vec<PbLvCollect>,
}

impl crate::packet::Required for PbBookCollect {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbBookCond {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub unlock_ids: Vec<u32>,
}

impl crate::packet::Required for PbBookCond {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbBuildRefresh {
    #[prost(uint32, required, tag = "1")]
    pub build_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub refresh_time: u32,
}

impl crate::packet::Required for PbBuildRefresh {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbCapState {
    #[prost(uint32, required, tag = "1")]
    pub dress_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub cap_id: u32,
}

impl crate::packet::Required for PbCapState {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbCardImage {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbCardImage {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbDressColor {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub color: u32,
}

impl crate::packet::Required for PbDressColor {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbEmployee {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub tid: u32,
    #[prost(message, repeated, tag = "3")]
    pub attr_list: Vec<Keyvalue>,
}

impl crate::packet::Required for PbEmployee {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbEventEffect {
    #[prost(uint32, required, tag = "1")]
    pub food_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub add_per: u32,
}

impl crate::packet::Required for PbEventEffect {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbFinishActGroup {
    #[prost(uint32, required, tag = "1")]
    pub act_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub groups: Vec<u32>,
}

impl crate::packet::Required for PbFinishActGroup {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbFishSys {
    #[prost(uint32, required, tag = "1")]
    pub old_bait: u32,
    #[prost(uint32, required, tag = "2")]
    pub fish_rod: u32,
    #[prost(message, repeated, tag = "3")]
    pub fish_weight: Vec<PbFishWeight>,
}

impl crate::packet::Required for PbFishSys {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbFishWeight {
    #[prost(uint32, required, tag = "1")]
    pub fish_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub min_weight: u32,
    #[prost(uint32, required, tag = "3")]
    pub max_weight: u32,
    #[prost(uint32, required, tag = "4")]
    pub gold_state: u32,
}

impl crate::packet::Required for PbFishWeight {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbFloor {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub employee_list: Vec<u32>,
}

impl crate::packet::Required for PbFloor {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbFormulaDropInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbFormulaDropInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbFurniture {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, required, tag = "3")]
    pub time: u32,
}

impl crate::packet::Required for PbFurniture {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbFurnitureData {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(int32, required, tag = "2")]
    pub x: i32,
    #[prost(int32, required, tag = "3")]
    pub y: i32,
    #[prost(uint32, required, tag = "4")]
    pub dir: u32,
}

impl crate::packet::Required for PbFurnitureData {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbGameTypeShip {
    #[prost(uint32, required, tag = "1")]
    pub game_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
}

impl crate::packet::Required for PbGameTypeShip {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbGatherShip {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub cur_power: u32,
    #[prost(uint32, required, tag = "3")]
    pub recover_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub add_exp: u32,
}

impl crate::packet::Required for PbGatherShip {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbGoods {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbGoods {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIsland {
    #[prost(message, required, tag = "1")]
    pub public_data: PbIslandPublic,
    #[prost(message, optional, tag = "2")]
    pub private_data: Option<PbIslandPrivate>,
}

impl crate::packet::Required for PbIsland {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandAchievementSys {
    #[prost(message, repeated, tag = "1")]
    pub achieve_list: Vec<PbIslandAchievent>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub finish_list: Vec<u32>,
}

impl crate::packet::Required for PbIslandAchievementSys {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandAchievent {
    #[prost(uint32, required, tag = "1")]
    pub event_arg: u32,
    #[prost(uint32, required, tag = "2")]
    pub event_type: u32,
    #[prost(uint32, required, tag = "3")]
    pub value: u32,
}

impl crate::packet::Required for PbIslandAchievent {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandAppointArea {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub part_list: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub formula_list: Vec<PbUseFormula>,
}

impl crate::packet::Required for PbIslandAppointArea {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandAppointAreaAward {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub exp: u32,
    #[prost(uint32, required, tag = "4")]
    pub formula_id: u32,
    #[prost(message, repeated, tag = "5")]
    pub formula_drop_list: Vec<PbFormulaDropInfo>,
    #[prost(uint32, required, tag = "6")]
    pub main_num: u32,
    #[prost(uint32, required, tag = "7")]
    pub other_num: u32,
}

impl crate::packet::Required for PbIslandAppointAreaAward {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandBuff {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub start_time: u32,
}

impl crate::packet::Required for PbIslandBuff {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21519 {
    #[prost(message, required, tag = "1")]
    pub build: PbIslandBuild,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandBuild {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub ship_appoint_list: Vec<PbIslandShipAppoint>,
    #[prost(message, repeated, tag = "3")]
    pub award_list: Vec<PbIslandAppointAreaAward>,
    #[prost(message, repeated, tag = "4")]
    pub appoint_list: Vec<PbIslandAppointArea>,
    #[prost(message, optional, tag = "5")]
    pub build_collect: Option<PbIslandBuildCollect>,
    #[prost(message, repeated, tag = "6")]
    pub hand_list: Vec<PbIslandHandArea>,
}

impl crate::packet::Required for PbIslandBuild {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandBuildCollect {
    #[prost(uint32, required, tag = "1")]
    pub get_num: u32,
    #[prost(uint32, required, tag = "2")]
    pub refresh_time: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub collect_list: Vec<u32>,
}

impl crate::packet::Required for PbIslandBuildCollect {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandCollectFragment {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
    #[prost(uint32, required, tag = "3")]
    pub mark: u32,
}

impl crate::packet::Required for PbIslandCollectFragment {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandCollectItem {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub had_fragment: Vec<u32>,
}

impl crate::packet::Required for PbIslandCollectItem {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandCollectSys {
    #[prost(message, repeated, tag = "1")]
    pub collect_item: Vec<PbIslandCollectItem>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub finish_list: Vec<u32>,
}

impl crate::packet::Required for PbIslandCollectSys {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandCurDress {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
}

impl crate::packet::Required for PbIslandCurDress {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandDressNum {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
    #[prost(uint32, required, tag = "3")]
    pub read: u32,
    #[prost(uint32, required, tag = "4")]
    pub time: u32,
}

impl crate::packet::Required for PbIslandDressNum {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandDressUser {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
    #[prost(uint32, required, tag = "3")]
    pub color: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub color_list: Vec<u32>,
}

impl crate::packet::Required for PbIslandDressUser {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandGlobalBuff {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub forever_list: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub limit_list: Vec<PbIslandBuff>,
}

impl crate::packet::Required for PbIslandGlobalBuff {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandHandArea {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
    #[prost(uint32, required, tag = "3")]
    pub formula_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub end_time: u32,
}

impl crate::packet::Required for PbIslandHandArea {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandItem {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbIslandItem {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandLabel {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbIslandLabel {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandMake {
    #[prost(uint32, required, tag = "1")]
    pub make_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbIslandMake {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandNode {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub event_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub is_new: u32,
}

impl crate::packet::Required for PbIslandNode {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandNpc {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub object_id: u32,
}

impl crate::packet::Required for PbIslandNpc {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandOrderShipLoad {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
    #[prost(uint32, required, tag = "3")]
    pub state: u32,
}

impl crate::packet::Required for PbIslandOrderShipLoad {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandOrderShipSlot {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
    #[prost(uint32, required, tag = "3")]
    pub load_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub get_time: u32,
    #[prost(message, repeated, tag = "5")]
    pub cost: Vec<PbIslandOrderShipLoad>,
    #[prost(message, repeated, tag = "6")]
    pub reward: Vec<PbIslandItem>,
    #[prost(uint32, required, tag = "7")]
    pub finish_num: u32,
    #[prost(uint32, required, tag = "8")]
    pub auto_time: u32,
}

impl crate::packet::Required for PbIslandOrderShipSlot {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 7, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandOrderSlot {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "3")]
    pub cur_select: u32,
    #[prost(uint32, required, tag = "4")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub submit_time: u32,
    #[prost(uint32, required, tag = "6")]
    pub position: u32,
    #[prost(uint32, required, tag = "7")]
    pub dialog_id: u32,
    #[prost(message, repeated, tag = "8")]
    pub cost: Vec<PbIslandItem>,
    #[prost(uint32, required, tag = "9")]
    pub order_lv: u32,
    #[prost(uint32, required, tag = "10")]
    pub view_flag: u32,
}

impl crate::packet::Required for PbIslandOrderSlot {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 9, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandOrderSystem {
    #[prost(uint32, required, tag = "1")]
    pub favor: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub get_favor: Vec<u32>,
    #[prost(uint32, required, tag = "3")]
    pub daily_select: u32,
    #[prost(uint32, required, tag = "4")]
    pub daily_slot_num: u32,
    #[prost(uint32, required, tag = "5")]
    pub time_slot_num: u32,
    #[prost(message, repeated, tag = "6")]
    pub slot_list: Vec<PbIslandOrderSlot>,
    #[prost(message, repeated, tag = "7")]
    pub ship_slot_list: Vec<PbIslandOrderShipSlot>,
    #[prost(message, repeated, tag = "8")]
    pub speed_list: Vec<PbSpeedUse>,
    #[prost(uint32, required, tag = "9")]
    pub ship_refresh: u32,
    #[prost(message, repeated, tag = "10")]
    pub appoint_list: Vec<PbShipOrderAppoint>,
    #[prost(message, repeated, tag = "11")]
    pub act_group: Vec<PbFinishActGroup>,
}

impl crate::packet::Required for PbIslandOrderSystem {
    const REQUIRED: &'static [u32] = &[1, 3, 4, 5, 9];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandPartEffect {
    #[prost(uint32, required, tag = "1")]
    pub num: u32,
    #[prost(uint32, required, tag = "2")]
    pub cost_extra: u32,
    #[prost(uint32, required, tag = "3")]
    pub main_extra: u32,
    #[prost(uint32, required, tag = "4")]
    pub other_extra: u32,
}

impl crate::packet::Required for PbIslandPartEffect {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandPrivate {
    #[prost(uint32, required, tag = "1")]
    pub open_flag: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub white_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub black_list: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub visitor_history: Vec<PbVisitor>,
    #[prost(message, repeated, tag = "5")]
    pub item_list: Vec<PbIslandItem>,
    #[prost(message, repeated, tag = "6")]
    pub item_list_cache: Vec<PbIslandItem>,
    #[prost(message, repeated, tag = "7")]
    pub furniture_list: Vec<PbFurniture>,
    #[prost(message, repeated, tag = "8")]
    pub shop_list: Vec<PbShop>,
    #[prost(message, required, tag = "9")]
    pub order_system: PbIslandOrderSystem,
    #[prost(string, required, tag = "10")]
    pub invite_code: String,
    #[prost(uint32, required, tag = "11")]
    pub daily_timestamp: u32,
    #[prost(message, repeated, tag = "12")]
    pub daily_list: Vec<Kvdata>,
    #[prost(message, repeated, tag = "13")]
    pub season_review_list: Vec<PbIslandSeasonReview>,
    #[prost(message, required, tag = "14")]
    pub season: PbIslandSeason,
    #[prost(message, required, tag = "15")]
    pub collect_sys: PbIslandCollectSys,
    #[prost(message, repeated, tag = "16")]
    pub formula_num: Vec<PbUseFormula>,
    #[prost(message, required, tag = "17")]
    pub user_dress: PbIslandUserDressSys,
    #[prost(message, required, tag = "18")]
    pub achievement_sys: PbIslandAchievementSys,
    #[prost(message, required, tag = "19")]
    pub global_buff: PbIslandGlobalBuff,
    #[prost(message, repeated, tag = "20")]
    pub speed_tickets: Vec<PbSpeedupTicket>,
    #[prost(uint32, repeated, tag = "21", packed = "false")]
    pub action_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "22", packed = "false")]
    pub action_feedback_npc_list: Vec<u32>,
    #[prost(message, repeated, tag = "23")]
    pub flag_list: Vec<PbSetFlag>,
    #[prost(message, required, tag = "24")]
    pub view_book: PbViewBook,
    #[prost(uint32, repeated, tag = "25", packed = "false")]
    pub follow_ships: Vec<u32>,
    #[prost(message, repeated, tag = "26")]
    pub image_list: Vec<PbCardImage>,
    #[prost(message, required, tag = "27")]
    pub fish_sys: PbFishSys,
}

impl crate::packet::Required for PbIslandPrivate {
    const REQUIRED: &'static [u32] = &[1, 9, 10, 11, 14, 15, 17, 18, 19, 24, 27];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandPublic {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
    #[prost(uint32, required, tag = "3")]
    pub exp: u32,
    #[prost(uint32, required, tag = "4")]
    pub storage_level: u32,
    #[prost(string, required, tag = "5")]
    pub name: String,
    #[prost(message, required, tag = "6")]
    pub tech: PbIslandTech,
    #[prost(uint32, required, tag = "7")]
    pub prosperity: u32,
    #[prost(uint32, repeated, tag = "8", packed = "false")]
    pub ability_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "9", packed = "false")]
    pub prosperity_rewarded: Vec<u32>,
    #[prost(message, required, tag = "10")]
    pub ship_sys: PbIslandShipSys,
    #[prost(uint32, required, tag = "11")]
    pub agora_level: u32,
    #[prost(message, required, tag = "12")]
    pub placed_data: PbPlacementData,
    #[prost(uint32, repeated, tag = "13", packed = "false")]
    pub flag_list: Vec<u32>,
    #[prost(uint32, required, tag = "14")]
    pub tree_gift_timestamp: u32,
    #[prost(uint32, required, tag = "15")]
    pub tree_gift_count: u32,
    #[prost(uint32, repeated, tag = "16", packed = "false")]
    pub tree_gift_invited: Vec<u32>,
    #[prost(uint32, repeated, tag = "17", packed = "false")]
    pub tree_gift_visitor: Vec<u32>,
    #[prost(message, required, tag = "18")]
    pub task_info: PbIslandTask,
    #[prost(message, required, tag = "19")]
    pub trade_sys: PbIslandTradeSys,
    #[prost(message, repeated, tag = "20")]
    pub build_list: Vec<PbIslandBuild>,
    #[prost(message, required, tag = "21")]
    pub treasure: PbIslandTreasure,
}

impl crate::packet::Required for PbIslandPublic {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 14, 15, 18, 19, 21];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandSeason {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pt: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub fetch_list: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub count_list: Vec<Kvdata>,
}

impl crate::packet::Required for PbIslandSeason {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandSeasonReview {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub count_list: Vec<Kvdata>,
}

impl crate::packet::Required for PbIslandSeasonReview {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandShip {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub lv: u32,
    #[prost(uint32, required, tag = "3")]
    pub exp: u32,
    #[prost(uint32, required, tag = "4")]
    pub break_lv: u32,
    #[prost(uint32, required, tag = "5")]
    pub skill_lv: u32,
    #[prost(uint32, required, tag = "6")]
    pub power: u32,
    #[prost(uint32, required, tag = "7")]
    pub recover_time: u32,
    #[prost(message, repeated, tag = "8")]
    pub buff_list: Vec<PbIslandBuff>,
    #[prost(message, repeated, tag = "9")]
    pub extra_attr_list: Vec<PbShipAttr>,
    #[prost(uint32, required, tag = "10")]
    pub up_limit_state: u32,
    #[prost(uint32, required, tag = "11")]
    pub cur_skin_id: u32,
    #[prost(message, required, tag = "12")]
    pub work_place: PbShipWorkPlace,
    #[prost(uint32, required, tag = "13")]
    pub skill_use_state: u32,
}

impl crate::packet::Required for PbIslandShip {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 13];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandShipAppoint {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub max_times: u32,
    #[prost(uint32, required, tag = "4")]
    pub get_times: u32,
    #[prost(uint32, required, tag = "5")]
    pub formula_id: u32,
    #[prost(uint32, required, tag = "6")]
    pub start_time: u32,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub cost_time_list: Vec<u32>,
    #[prost(uint32, required, tag = "8")]
    pub speed_time: u32,
    #[prost(message, repeated, tag = "9")]
    pub times_extra: Vec<PbIslandPartEffect>,
}

impl crate::packet::Required for PbIslandShipAppoint {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandShipPower {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub power: u32,
}

impl crate::packet::Required for PbIslandShipPower {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandShipSkin {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub skin_list: Vec<PbIslandSkin>,
}

impl crate::packet::Required for PbIslandShipSkin {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandShipSys {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub invite_list: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub ship_list: Vec<PbIslandShip>,
    #[prost(message, repeated, tag = "3")]
    pub had_dress: Vec<PbIslandDressNum>,
    #[prost(message, repeated, tag = "4")]
    pub wear_list: Vec<PbIslandShipWear>,
    #[prost(message, repeated, tag = "5")]
    pub skin_list: Vec<PbIslandShipSkin>,
    #[prost(message, repeated, tag = "6")]
    pub game_ship_list: Vec<PbGameTypeShip>,
}

impl crate::packet::Required for PbIslandShipSys {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandShipWear {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub dress_id: u32,
}

impl crate::packet::Required for PbIslandShipWear {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandSkin {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub color_id: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub color_list: Vec<u32>,
}

impl crate::packet::Required for PbIslandSkin {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandTask {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub task_id_list_finish: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub task_list: Vec<PbTask>,
    #[prost(uint32, required, tag = "3")]
    pub focus_id: u32,
    #[prost(message, repeated, tag = "4")]
    pub task_list_random: Vec<PbTaskRandom>,
    #[prost(uint32, required, tag = "5")]
    pub week_daily_task_num: u32,
}

impl crate::packet::Required for PbIslandTask {
    const REQUIRED: &'static [u32] = &[3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandTech {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub finish_list: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub repeat_finish_list: Vec<PbRepeatFinish>,
}

impl crate::packet::Required for PbIslandTech {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandTrade {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub lv: u32,
    #[prost(uint32, required, tag = "3")]
    pub total_sell: u32,
    #[prost(message, repeated, tag = "4")]
    pub sell_list: Vec<PbTradeSellFood>,
    #[prost(message, repeated, tag = "5")]
    pub rest_list: Vec<PbTradeFood>,
    #[prost(message, repeated, tag = "6")]
    pub post_list: Vec<PbTradePost>,
    #[prost(uint32, required, tag = "7")]
    pub end_time: u32,
    #[prost(uint32, required, tag = "8")]
    pub speed_time: u32,
}

impl crate::packet::Required for PbIslandTrade {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 7, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandTradeSys {
    #[prost(uint32, required, tag = "1")]
    pub today_event: u32,
    #[prost(uint32, required, tag = "2")]
    pub today_trade: u32,
    #[prost(message, repeated, tag = "3")]
    pub effect: Vec<PbEventEffect>,
    #[prost(message, repeated, tag = "4")]
    pub today_num: Vec<PbTradeNum>,
    #[prost(message, repeated, tag = "5")]
    pub trade_list: Vec<PbIslandTrade>,
    #[prost(message, repeated, tag = "6")]
    pub presell_list: Vec<PbTradePresell>,
}

impl crate::packet::Required for PbIslandTradeSys {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandTreasure {
    #[prost(uint32, required, tag = "1")]
    pub week_buy_num: u32,
    #[prost(message, repeated, tag = "2")]
    pub sell_list: Vec<PbTreSellList>,
    #[prost(message, repeated, tag = "3")]
    pub price_list: Vec<PbTreHistoryPrice>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub invite_list: Vec<u32>,
}

impl crate::packet::Required for PbIslandTreasure {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandUserDressSys {
    #[prost(message, repeated, tag = "1")]
    pub cur_dress: Vec<PbIslandCurDress>,
    #[prost(message, repeated, tag = "2")]
    pub had_dress: Vec<PbIslandDressUser>,
    #[prost(message, repeated, tag = "3")]
    pub cap_list: Vec<PbCapState>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub twin_cur_list: Vec<u32>,
}

impl crate::packet::Required for PbIslandUserDressSys {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbIslandWildGather {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
    #[prost(uint32, required, tag = "3")]
    pub state: u32,
    #[prost(uint32, required, tag = "4")]
    pub mark: u32,
    #[prost(uint32, required, tag = "5")]
    pub refresh_time: u32,
}

impl crate::packet::Required for PbIslandWildGather {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbLastRound {
    #[prost(uint32, required, tag = "1")]
    pub balance: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub floor_income: Vec<u32>,
}

impl crate::packet::Required for PbLastRound {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbLvCollect {
    #[prost(uint32, required, tag = "1")]
    pub lv: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
}

impl crate::packet::Required for PbLvCollect {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbObject {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(message, repeated, tag = "3")]
    pub slots: Vec<PbSlot>,
    #[prost(uint32, required, tag = "4")]
    pub status: u32,
}

impl crate::packet::Required for PbObject {
    const REQUIRED: &'static [u32] = &[1, 2, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbOrder {
    #[prost(uint32, required, tag = "1")]
    pub cur_order: u32,
    #[prost(uint32, required, tag = "2")]
    pub active_time: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub employee_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub finish_order_list: Vec<u32>,
}

impl crate::packet::Required for PbOrder {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbPlacementData {
    #[prost(message, repeated, tag = "1")]
    pub placed_list: Vec<PbFurnitureData>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub floor_data: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub tile_data: Vec<u32>,
}

impl crate::packet::Required for PbPlacementData {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbPlacementTheme {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(message, required, tag = "3")]
    pub placed_data: PbPlacementData,
}

impl crate::packet::Required for PbPlacementTheme {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbPlayer {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
    #[prost(string, required, tag = "3")]
    pub name: String,
    #[prost(uint32, required, tag = "4")]
    pub level: u32,
    #[prost(message, required, tag = "5")]
    pub display: Displayinfo,
    #[prost(uint32, required, tag = "6")]
    pub map_id: u32,
    #[prost(message, repeated, tag = "7")]
    pub cur_dress: Vec<PbIslandCurDress>,
    #[prost(message, repeated, tag = "8")]
    pub dress_color: Vec<PbDressColor>,
}

impl crate::packet::Required for PbPlayer {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbPlayerPosRecord {
    #[prost(uint32, required, tag = "1")]
    pub map_id: u32,
    #[prost(message, required, tag = "2")]
    pub position: PbVector3,
    #[prost(message, required, tag = "3")]
    pub rotation: PbVector3,
}

impl crate::packet::Required for PbPlayerPosRecord {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbQuaternion {
    #[prost(float, required, tag = "1")]
    pub x: f32,
    #[prost(float, required, tag = "2")]
    pub y: f32,
    #[prost(float, required, tag = "3")]
    pub z: f32,
    #[prost(float, required, tag = "4")]
    pub w: f32,
}

impl crate::packet::Required for PbQuaternion {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbRepeatFinish {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbRepeatFinish {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbSetFlag {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub flag: u32,
}

impl crate::packet::Required for PbSetFlag {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbShipAttr {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
}

impl crate::packet::Required for PbShipAttr {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbShipOrderAppoint {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub view_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub cost: Vec<PbIslandItem>,
    #[prost(message, repeated, tag = "4")]
    pub reward: Vec<PbIslandItem>,
}

impl crate::packet::Required for PbShipOrderAppoint {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbShipWorkPlace {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub place: u32,
}

impl crate::packet::Required for PbShipWorkPlace {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbShop {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exist_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub refresh_time: u32,
    #[prost(message, repeated, tag = "4")]
    pub goods_list: Vec<PbGoods>,
    #[prost(uint32, required, tag = "5")]
    pub refresh_count: u32,
}

impl crate::packet::Required for PbShop {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbSlot {
    #[prost(uint32, required, tag = "1")]
    pub slot_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub owner_id: u32,
}

impl crate::packet::Required for PbSlot {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbSpeedupKey {
    #[prost(uint32, required, tag = "1")]
    pub speed_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub end_time: u32,
}

impl crate::packet::Required for PbSpeedupKey {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbSpeedupTicket {
    #[prost(message, required, tag = "1")]
    pub key: PbSpeedupKey,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbSpeedupTicket {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbSpeedUse {
    #[prost(uint32, required, tag = "1")]
    pub slot_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub speed_time: u32,
}

impl crate::packet::Required for PbSpeedUse {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbSyncObject {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, optional, tag = "2")]
    pub pos: Option<PbVectorUnderscore3>,
    #[prost(message, optional, tag = "3")]
    pub dir: Option<PbQuaternion>,
    #[prost(int32, repeated, tag = "4", packed = "false")]
    pub status: Vec<i32>,
}

impl crate::packet::Required for PbSyncObject {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTask {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub timestamp: u32,
    #[prost(message, repeated, tag = "3")]
    pub process_list: Vec<PbTaskProcess>,
}

impl crate::packet::Required for PbTask {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTaskProcess {
    #[prost(uint32, required, tag = "1")]
    pub target_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub target_count: u32,
}

impl crate::packet::Required for PbTaskProcess {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTaskRandom {
    #[prost(uint32, required, tag = "1")]
    pub task_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub timestamp: u32,
}

impl crate::packet::Required for PbTaskRandom {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTradeFood {
    #[prost(uint32, required, tag = "1")]
    pub food_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbTradeFood {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTradeNum {
    #[prost(uint32, required, tag = "1")]
    pub trade_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbTradeNum {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTradePost {
    #[prost(uint32, required, tag = "1")]
    pub post_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
}

impl crate::packet::Required for PbTradePost {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTradePresell {
    #[prost(uint32, required, tag = "1")]
    pub trade_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub sell_num_min: u32,
    #[prost(uint32, required, tag = "3")]
    pub sell_num_max: u32,
    #[prost(uint32, required, tag = "4")]
    pub sell_money_min: u32,
    #[prost(uint32, required, tag = "5")]
    pub sell_money_max: u32,
}

impl crate::packet::Required for PbTradePresell {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTradeSellFood {
    #[prost(uint32, required, tag = "1")]
    pub food_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
    #[prost(uint32, required, tag = "3")]
    pub sell_money: u32,
}

impl crate::packet::Required for PbTradeSellFood {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTreHistoryPrice {
    #[prost(uint32, required, tag = "1")]
    pub timestamp: u32,
    #[prost(uint32, required, tag = "2")]
    pub price: u32,
}

impl crate::packet::Required for PbTreHistoryPrice {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbTreSellList {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbTreSellList {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbUseFormula {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for PbUseFormula {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbVector3 {
    #[prost(float, required, tag = "1")]
    pub x: f32,
    #[prost(float, required, tag = "2")]
    pub y: f32,
    #[prost(float, required, tag = "3")]
    pub z: f32,
}

impl crate::packet::Required for PbVector3 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbVectorUnderscore3 {
    #[prost(float, required, tag = "1")]
    pub x: f32,
    #[prost(float, required, tag = "2")]
    pub y: f32,
    #[prost(float, required, tag = "3")]
    pub z: f32,
}

impl crate::packet::Required for PbVectorUnderscore3 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbViewBook {
    #[prost(message, repeated, tag = "1")]
    pub cond_list: Vec<PbBookCond>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub book_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub book_awards: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub book_collects: Vec<PbBookCollect>,
    #[prost(message, repeated, tag = "5")]
    pub item_list: Vec<PbIslandItem>,
}

impl crate::packet::Required for PbViewBook {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PbVisitor {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub time: u32,
    #[prost(uint32, required, tag = "4")]
    pub cmd: u32,
}

impl crate::packet::Required for PbVisitor {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PersonShipInPage {
    #[prost(uint32, required, tag = "1")]
    pub page_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_ids: Vec<u32>,
}

impl crate::packet::Required for PersonShipInPage {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PhoneInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(uint32, required, tag = "3")]
    pub read_flag: u32,
}

impl crate::packet::Required for PhoneInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PlayerInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub lv: u32,
    #[prost(message, optional, tag = "4")]
    pub display: Option<Displayinfo>,
}

impl crate::packet::Required for PlayerInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PopInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub intimacy: u32,
    #[prost(uint32, required, tag = "3")]
    pub dorm_icon: u32,
}

impl crate::packet::Required for PopInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PortInfo {
    #[prost(uint32, required, tag = "1")]
    pub port_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub task_list: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub goods_list: Vec<GoodsInfo>,
    #[prost(uint32, required, tag = "4")]
    pub next_refresh_time: u32,
}

impl crate::packet::Required for PortInfo {
    const REQUIRED: &'static [u32] = &[1, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Presetfleet {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub commandersid: Vec<Commandersinfo>,
    #[prost(string, required, tag = "3")]
    pub name: String,
}

impl crate::packet::Required for Presetfleet {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcBidKingEventEffect {
    #[prost(uint32, required, tag = "1")]
    pub event_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub int_value: u32,
    #[prost(message, repeated, tag = "3")]
    pub item_list: Vec<PtgcBidKingItem>,
}

impl crate::packet::Required for PtgcBidKingEventEffect {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcBidKingItem {
    #[prost(uint32, required, tag = "1")]
    pub uid: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(uint32, required, tag = "3")]
    pub rarity: u32,
    #[prost(message, repeated, tag = "4")]
    pub pos: Vec<PtgcBidKingItemPos>,
    #[prost(uint32, required, tag = "5")]
    pub price: u32,
}

impl crate::packet::Required for PtgcBidKingItem {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcBidKingItemPos {
    #[prost(uint32, required, tag = "1")]
    pub x: u32,
    #[prost(uint32, required, tag = "2")]
    pub y: u32,
}

impl crate::packet::Required for PtgcBidKingItemPos {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcBidKingPlayer {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub sort: u32,
    #[prost(message, required, tag = "3")]
    pub player_info: PtgcPlayer,
}

impl crate::packet::Required for PtgcBidKingPlayer {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcCheatBarBomb {
    #[prost(uint32, required, tag = "1")]
    pub bomb_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
}

impl crate::packet::Required for PtgcCheatBarBomb {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcCheatBarCard {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
}

impl crate::packet::Required for PtgcCheatBarCard {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcCheatBarPlayer {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub seat: u32,
    #[prost(uint32, required, tag = "3")]
    pub card_num: u32,
    #[prost(message, repeated, tag = "4")]
    pub bomb_list: Vec<PtgcCheatBarBomb>,
    #[prost(uint32, required, tag = "5")]
    pub is_auto: u32,
    #[prost(uint32, required, tag = "6")]
    pub round_num: u32,
    #[prost(message, required, tag = "7")]
    pub player_info: PtgcPlayer,
}

impl crate::packet::Required for PtgcCheatBarPlayer {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcGameUserView {
    #[prost(uint32, required, tag = "1")]
    pub game_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub skin_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub color: u32,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub dress_list: Vec<u32>,
}

impl crate::packet::Required for PtgcGameUserView {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcPlayer {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
    #[prost(string, required, tag = "3")]
    pub name: String,
    #[prost(string, required, tag = "4")]
    pub guild_name: String,
    #[prost(message, optional, tag = "5")]
    pub display: Option<Displayinfo>,
    #[prost(message, repeated, tag = "6")]
    pub user_view: Vec<PtgcGameUserView>,
}

impl crate::packet::Required for PtgcPlayer {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcPlayerRank {
    #[prost(message, required, tag = "1")]
    pub player: PtgcPlayer,
    #[prost(uint32, required, tag = "2")]
    pub score: u32,
}

impl crate::packet::Required for PtgcPlayerRank {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcRoom {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "3")]
    pub game_type: u32,
    #[prost(message, repeated, tag = "4")]
    pub player_list: Vec<PtgcPlayer>,
    #[prost(message, repeated, tag = "5")]
    pub team_list: Vec<PtgcTeam>,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub ready_list: Vec<u32>,
    #[prost(uint32, required, tag = "7")]
    pub play_flag: u32,
}

impl crate::packet::Required for PtgcRoom {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcRoomSimple {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "3")]
    pub game_type: u32,
    #[prost(string, required, tag = "4")]
    pub name: String,
    #[prost(uint32, required, tag = "5")]
    pub player_num: u32,
    #[prost(uint32, required, tag = "6")]
    pub play_flag: u32,
}

impl crate::packet::Required for PtgcRoomSimple {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcTeam {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub user_id_list: Vec<u32>,
}

impl crate::packet::Required for PtgcTeam {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtLoveLetterMedal {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
    #[prost(uint32, required, tag = "3")]
    pub level: u32,
}

impl crate::packet::Required for PtLoveLetterMedal {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtOldLoverItem {
    #[prost(uint32, required, tag = "1")]
    pub item_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub group_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub year: u32,
}

impl crate::packet::Required for PtOldLoverItem {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtShipLoveLetter {
    #[prost(uint32, required, tag = "1")]
    pub group_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub letter_id_list: Vec<u32>,
}

impl crate::packet::Required for PtShipLoveLetter {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PPartyRole {
    #[prost(uint32, required, tag = "1")]
    pub tid: u32,
    #[prost(uint32, required, tag = "2")]
    pub bubble: u32,
    #[prost(uint32, required, tag = "3")]
    pub speech_bubble: u32,
}

impl crate::packet::Required for PPartyRole {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PSpecialRole {
    #[prost(uint32, required, tag = "1")]
    pub tid: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
    #[prost(uint32, required, tag = "3")]
    pub gift: u32,
}

impl crate::packet::Required for PSpecialRole {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct QuickReward {
    #[prost(message, repeated, tag = "1")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "2")]
    pub extra_drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for QuickReward {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct RankInfo {
    #[prost(uint32, required, tag = "1")]
    pub period: u32,
    #[prost(message, repeated, tag = "2")]
    pub rankuserinfo: Vec<RankUserInfo>,
}

impl crate::packet::Required for RankInfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct RankInfoP18 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub point: u32,
    #[prost(string, required, tag = "3")]
    pub name: String,
    #[prost(uint32, required, tag = "4")]
    pub lv: u32,
    #[prost(uint32, required, tag = "5")]
    pub arena_rank: u32,
    #[prost(message, optional, tag = "6")]
    pub display: Option<Displayinfo>,
}

impl crate::packet::Required for RankInfoP18 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct RankInfoP61 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub damage: u32,
}

impl crate::packet::Required for RankInfoP61 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct RankUserInfo {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for RankUserInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ReactchapterInfo {
    #[prost(uint32, required, tag = "1")]
    pub count: u32,
    #[prost(uint32, required, tag = "2")]
    pub active_timestamp: u32,
    #[prost(uint32, required, tag = "3")]
    pub active_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub daily_count: u32,
}

impl crate::packet::Required for ReactchapterInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct RefundShopinfo {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub buy_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub refund_time: u32,
}

impl crate::packet::Required for RefundShopinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Remapcount {
    #[prost(uint32, required, tag = "1")]
    pub chapter_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pos: u32,
    #[prost(uint32, required, tag = "3")]
    pub count: u32,
    #[prost(uint32, required, tag = "4")]
    pub flag: u32,
    #[prost(uint32, required, tag = "5")]
    pub act_id: u32,
}

impl crate::packet::Required for Remapcount {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ReplyFriend {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(uint32, required, tag = "2")]
    pub value: u32,
    #[prost(uint32, required, tag = "3")]
    pub time: u32,
}

impl crate::packet::Required for ReplyFriend {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Report {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub event_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub event_type: u32,
    #[prost(uint32, required, tag = "4")]
    pub score: u32,
    #[prost(message, repeated, tag = "5")]
    pub nodes: Vec<ReportNode>,
    #[prost(uint32, required, tag = "6")]
    pub status: u32,
}

impl crate::packet::Required for Report {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ReportNode {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub status: u32,
}

impl crate::packet::Required for ReportNode {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Resource {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for Resource {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ReturnUserInfo {
    #[prost(message, required, tag = "1")]
    pub user: Usersimpleinfo,
    #[prost(uint32, required, tag = "2")]
    pub pt: u32,
}

impl crate::packet::Required for ReturnUserInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc10019 {
    #[prost(message, repeated, tag = "1")]
    pub serverlist: Vec<Serverinfo>,
}

impl crate::packet::Required for Sc10019 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc10021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub serverlist: Vec<Serverinfo>,
    #[prost(uint32, required, tag = "3")]
    pub account_id: u32,
    #[prost(string, required, tag = "4")]
    pub server_ticket: String,
    #[prost(message, repeated, tag = "5")]
    pub notice_list: Vec<Noticeinfo>,
    #[prost(uint32, optional, tag = "6")]
    pub device: Option<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub limit_server_ids: Vec<u32>,
}

impl crate::packet::Required for Sc10021 {
    const REQUIRED: &'static [u32] = &[1, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc10023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub user_id: u32,
    #[prost(string, required, tag = "3")]
    pub server_ticket: String,
    #[prost(uint32, optional, tag = "4")]
    pub server_load: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    pub db_load: Option<u32>,
}

impl crate::packet::Required for Sc10023 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc10801 {
    #[prost(string, required, tag = "1")]
    pub gateway_ip: String,
    #[prost(uint32, required, tag = "2")]
    pub gateway_port: u32,
    #[prost(string, required, tag = "3")]
    pub url: String,
    #[prost(string, repeated, tag = "4", packed = "false")]
    pub version: Vec<String>,
    #[prost(string, optional, tag = "5")]
    pub proxy_ip: Option<String>,
    #[prost(uint32, optional, tag = "6")]
    pub proxy_port: Option<u32>,
    #[prost(uint32, required, tag = "7")]
    pub is_ts: u32,
    #[prost(uint32, required, tag = "8")]
    pub timestamp: u32,
    #[prost(uint32, required, tag = "9")]
    pub monday_0oclock_timestamp: u32,
    #[prost(string, repeated, tag = "10", packed = "false")]
    pub cdn_list: Vec<String>,
}

impl crate::packet::Required for Sc10801 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 7, 8, 9];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc10803 {
    #[prost(string, required, tag = "1")]
    pub gateway_ip: String,
    #[prost(uint32, required, tag = "2")]
    pub gateway_port: u32,
    #[prost(string, optional, tag = "3")]
    pub proxy_ip: Option<String>,
    #[prost(uint32, optional, tag = "4")]
    pub proxy_port: Option<u32>,
}

impl crate::packet::Required for Sc10803 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc10997 {
    #[prost(uint32, required, tag = "1")]
    pub version1: u32,
    #[prost(uint32, required, tag = "2")]
    pub version2: u32,
    #[prost(uint32, required, tag = "3")]
    pub version3: u32,
    #[prost(uint32, required, tag = "4")]
    pub version4: u32,
    #[prost(string, required, tag = "5")]
    pub gateway_ip: String,
    #[prost(uint32, required, tag = "6")]
    pub gateway_port: u32,
    #[prost(string, required, tag = "7")]
    pub url: String,
}

impl crate::packet::Required for Sc10997 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11000 {
    #[prost(uint32, required, tag = "1")]
    pub timestamp: u32,
    #[prost(uint32, required, tag = "2")]
    pub monday_0oclock_timestamp: u32,
}

impl crate::packet::Required for Sc11000 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11002 {
    #[prost(uint32, required, tag = "1")]
    pub timestamp: u32,
    #[prost(uint32, required, tag = "2")]
    pub monday_0oclock_timestamp: u32,
    #[prost(uint32, required, tag = "3")]
    pub ship_count: u32,
}

impl crate::packet::Required for Sc11002 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11003 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub level: u32,
    #[prost(uint32, required, tag = "4")]
    pub exp: u32,
    #[prost(message, repeated, tag = "5")]
    pub resource_list: Vec<Resource>,
    #[prost(uint32, required, tag = "6")]
    pub attack_count: u32,
    #[prost(uint32, required, tag = "7")]
    pub win_count: u32,
    #[prost(string, required, tag = "8")]
    pub adv: String,
    #[prost(message, repeated, tag = "9")]
    pub character: Vec<Kvdata>,
    #[prost(uint32, required, tag = "10")]
    pub ship_bag_max: u32,
    #[prost(uint32, required, tag = "11")]
    pub equip_bag_max: u32,
    #[prost(uint32, required, tag = "12")]
    pub gm_flag: u32,
    #[prost(uint32, required, tag = "13")]
    pub rank: u32,
    #[prost(uint32, required, tag = "14")]
    pub pvp_attack_count: u32,
    #[prost(uint32, required, tag = "15")]
    pub pvp_win_count: u32,
    #[prost(uint32, required, tag = "16")]
    pub collect_attack_count: u32,
    #[prost(uint32, required, tag = "17")]
    pub guide_index: u32,
    #[prost(uint32, required, tag = "18")]
    pub buy_oil_count: u32,
    #[prost(uint32, required, tag = "19")]
    pub chat_room_id: u32,
    #[prost(message, repeated, tag = "20")]
    pub card_list: Vec<Cardinfo>,
    #[prost(uint32, required, tag = "21")]
    pub max_rank: u32,
    #[prost(uint32, required, tag = "22")]
    pub register_time: u32,
    #[prost(uint32, required, tag = "23")]
    pub ship_count: u32,
    #[prost(uint32, required, tag = "24")]
    pub acc_pay_lv: u32,
    #[prost(uint32, repeated, tag = "25", packed = "false")]
    pub story_list: Vec<u32>,
    #[prost(uint32, required, tag = "26")]
    pub guild_wait_time: u32,
    #[prost(uint32, required, tag = "27")]
    pub chat_msg_ban_time: u32,
    #[prost(uint32, repeated, tag = "28", packed = "false")]
    pub flag_list: Vec<u32>,
    #[prost(message, repeated, tag = "29")]
    pub cd_list: Vec<Cooldown>,
    #[prost(uint32, required, tag = "30")]
    pub commander_bag_max: u32,
    #[prost(uint32, repeated, tag = "31", packed = "false")]
    pub medal_id: Vec<u32>,
    #[prost(message, repeated, tag = "32")]
    pub icon_frame_list: Vec<Idtimeinfo>,
    #[prost(message, repeated, tag = "33")]
    pub chat_frame_list: Vec<Idtimeinfo>,
    #[prost(message, optional, tag = "34")]
    pub display: Option<Displayinfo>,
    #[prost(uint32, required, tag = "35")]
    pub rmb: u32,
    #[prost(message, required, tag = "36")]
    pub appreciation: Appreciationinfo,
    #[prost(uint32, required, tag = "37")]
    pub theme_upload_not_allowed_time: u32,
    #[prost(message, repeated, tag = "38")]
    pub refund_shop_info_list: Vec<RefundShopinfo>,
    #[prost(uint32, repeated, tag = "39", packed = "false")]
    pub cartoon_read_mark: Vec<u32>,
    #[prost(uint32, repeated, tag = "40", packed = "false")]
    pub cartoon_collect_mark: Vec<u32>,
    #[prost(uint32, required, tag = "41")]
    pub random_ship_mode: u32,
    #[prost(message, repeated, tag = "42")]
    pub random_ship_list: Vec<Kvdata>,
    #[prost(uint32, required, tag = "43")]
    pub marry_ship: u32,
    #[prost(message, repeated, tag = "44")]
    pub taking_ship_list: Vec<ShipTakingData>,
    #[prost(uint32, repeated, tag = "45", packed = "false")]
    pub soundstory: Vec<u32>,
    #[prost(uint32, required, tag = "46")]
    pub child_display: u32,
    #[prost(message, required, tag = "47")]
    pub cover: LivingareaCover,
    #[prost(uint32, required, tag = "48")]
    pub mail_storeroom_lv: u32,
    #[prost(uint32, repeated, tag = "49", packed = "false")]
    pub battle_ui_list: Vec<u32>,
    #[prost(uint32, required, tag = "50")]
    pub battle_ui: u32,
    #[prost(message, repeated, tag = "51")]
    pub activity_medals: Vec<Kvdata>,
    #[prost(uint32, required, tag = "52")]
    pub new_guide_index: u32,
    #[prost(uint32, required, tag = "53")]
    pub loading_pic_open_flag: u32,
    #[prost(uint32, repeated, tag = "54", packed = "false")]
    pub loading_pic_id_list_1: Vec<u32>,
    #[prost(uint32, repeated, tag = "55", packed = "false")]
    pub loading_pic_id_list_2: Vec<u32>,
    #[prost(message, repeated, tag = "56")]
    pub illus: Vec<SkinIllus>,
}

impl crate::packet::Required for Sc11003 {
    const REQUIRED: &'static [u32] = &[
        1, 2, 3, 4, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 26, 27, 30,
        35, 36, 37, 41, 43, 46, 47, 48, 50, 52, 53,
    ];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11004 {
    #[prost(message, repeated, tag = "1")]
    pub resource_list: Vec<Resource>,
}

impl crate::packet::Required for Sc11004 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11015 {
    #[prost(message, repeated, tag = "1")]
    pub buff_list: Vec<Benefitbuff>,
}

impl crate::packet::Required for Sc11015 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11018 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc11018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11020 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11022 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11024 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub shop_info: Vec<RefundShopinfo>,
}

impl crate::packet::Required for Sc11024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11026 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11026 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11028 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11028 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11031 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11031 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11033 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11033 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11035 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11035 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11101 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(string, optional, tag = "2")]
    pub msg: Option<String>,
}

impl crate::packet::Required for Sc11101 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11200 {
    #[prost(message, repeated, tag = "1")]
    pub activity_list: Vec<Activityinfo>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub hx_list: Vec<u32>,
}

impl crate::packet::Required for Sc11200 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11201 {
    #[prost(message, required, tag = "1")]
    pub activity_info: Activityinfo,
}

impl crate::packet::Required for Sc11201 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11203 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "3")]
    pub build: Vec<Buildinfo>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub number: Vec<u32>,
    #[prost(message, repeated, tag = "5")]
    pub return_user_list: Vec<ReturnUserInfo>,
    #[prost(message, repeated, tag = "7")]
    pub collection_list: Vec<Collectioninfo>,
    #[prost(message, repeated, tag = "8")]
    pub task_list: Vec<Taskinfo>,
}

impl crate::packet::Required for Sc11203 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11205 {
    #[prost(uint32, required, tag = "1")]
    pub activity_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub result: u32,
}

impl crate::packet::Required for Sc11205 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11207 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11207 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11209 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11209 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11210 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub permanent_activity: Vec<u32>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub permanent_now: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub progress: Vec<Kvdata>,
}

impl crate::packet::Required for Sc11210 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11213 {
    #[prost(uint32, required, tag = "1")]
    pub activity_re_timer_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub activity_re_id: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub finish_re_id: Vec<u32>,
}

impl crate::packet::Required for Sc11213 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11215 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11215 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11217 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11217 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11300 {
    #[prost(message, repeated, tag = "1")]
    pub notice_list: Vec<Noticeinfo>,
}

impl crate::packet::Required for Sc11300 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11402 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub room_id: u32,
}

impl crate::packet::Required for Sc11402 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11502 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(string, required, tag = "2")]
    pub pay_id: String,
    #[prost(string, required, tag = "3")]
    pub url: String,
    #[prost(string, required, tag = "4")]
    pub order_sign: String,
}

impl crate::packet::Required for Sc11502 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11505 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub shop_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub gem: u32,
    #[prost(uint32, required, tag = "4")]
    pub gem_free: u32,
}

impl crate::packet::Required for Sc11505 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11507 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11507 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11509 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11509 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11514 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(string, required, tag = "2")]
    pub pay_id: String,
    #[prost(string, required, tag = "3")]
    pub url: String,
    #[prost(string, required, tag = "4")]
    pub order_sign: String,
}

impl crate::packet::Required for Sc11514 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11516 {
    #[prost(string, required, tag = "1")]
    pub group: String,
}

impl crate::packet::Required for Sc11516 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11602 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub emoji_list: Vec<u32>,
}

impl crate::packet::Required for Sc11602 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11604 {
    #[prost(uint32, required, tag = "1")]
    pub state: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub system_list: Vec<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub fail_count: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub fail_cd: Option<u32>,
    #[prost(string, optional, tag = "5")]
    pub notice: Option<String>,
}

impl crate::packet::Required for Sc11604 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11606 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11606 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11608 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11608 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11610 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11610 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11702 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub data: Option<InsMessage>,
}

impl crate::packet::Required for Sc11702 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11704 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub data: Option<InsMessage>,
}

impl crate::packet::Required for Sc11704 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11706 {
    #[prost(message, repeated, tag = "1")]
    pub ins_message_list: Vec<InsMessage>,
}

impl crate::packet::Required for Sc11706 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11711 {
    #[prost(message, repeated, tag = "1")]
    pub groups: Vec<JuusGroup>,
}

impl crate::packet::Required for Sc11711 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11713 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub op_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc11713 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11715 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11715 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11717 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11717 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11719 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11719 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11721 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11721 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11723 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub result_list: Vec<u32>,
    #[prost(uint32, required, tag = "2")]
    pub op_time: u32,
}

impl crate::packet::Required for Sc11723 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11752 {
    #[prost(uint32, required, tag = "1")]
    pub active: u32,
    #[prost(uint32, optional, tag = "2")]
    pub return_lv: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub return_time: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub ship_number: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    pub last_offline_time: Option<u32>,
    #[prost(uint32, optional, tag = "6")]
    pub pt: Option<u32>,
    #[prost(uint32, optional, tag = "7")]
    pub sign_cnt: Option<u32>,
    #[prost(uint32, optional, tag = "8")]
    pub sign_last_time: Option<u32>,
    #[prost(uint32, optional, tag = "9")]
    pub pt_stage: Option<u32>,
}

impl crate::packet::Required for Sc11752 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11754 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc11754 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11756 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc11756 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11801 {
    #[prost(uint32, required, tag = "1")]
    pub ship_count: u32,
}

impl crate::packet::Required for Sc11801 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12001 {
    #[prost(message, repeated, tag = "1")]
    pub shiplist: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc12001 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub build_info: Vec<Buildinfo>,
}

impl crate::packet::Required for Sc12003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12005 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Sc12005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub pos_list: Vec<u32>,
}

impl crate::packet::Required for Sc12009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12010 {
    #[prost(message, repeated, tag = "1")]
    pub ship_list: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc12010 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12018 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12024 {
    #[prost(uint32, required, tag = "1")]
    pub worklist_count: u32,
    #[prost(message, repeated, tag = "2")]
    pub worklist_list: Vec<Buildinfo>,
    #[prost(uint32, required, tag = "3")]
    pub draw_count_1: u32,
    #[prost(uint32, required, tag = "4")]
    pub draw_count_10: u32,
    #[prost(uint32, required, tag = "5")]
    pub exchange_count: u32,
}

impl crate::packet::Required for Sc12024 {
    const REQUIRED: &'static [u32] = &[1, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12026 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub ship_list: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc12026 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12028 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12028 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12030 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub ship_list: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc12030 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12031 {
    #[prost(uint32, required, tag = "1")]
    pub energy_auto_increase_time: u32,
}

impl crate::packet::Required for Sc12031 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12033 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
}

impl crate::packet::Required for Sc12033 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12035 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12035 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12037 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12037 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12039 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12039 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12041 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12041 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12042 {
    #[prost(message, repeated, tag = "1")]
    pub ship_list: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc12042 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12044 {
    #[prost(message, repeated, tag = "1")]
    pub info_list: Vec<BuildInfo>,
}

impl crate::packet::Required for Sc12044 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12046 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12046 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12048 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc12048 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12101 {
    #[prost(message, repeated, tag = "1")]
    pub group_list: Vec<FleetGroupinfo>,
}

impl crate::packet::Required for Sc12101 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12103 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12103 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12105 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12105 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12201 {
    #[prost(message, repeated, tag = "1")]
    pub skin_list: Vec<Idtimeinfo>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub forbidden_skin_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub forbidden_skin_type: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub forbidden_list: Vec<SkinForbidden>,
}

impl crate::packet::Required for Sc12201 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12203 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12203 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12205 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12205 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12207 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12207 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12209 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12209 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12211 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12211 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12213 {
    #[prost(message, repeated, tag = "1")]
    pub ship_count_list: Vec<Kvdata>,
}

impl crate::packet::Required for Sc12213 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12302 {
    #[prost(message, repeated, tag = "1")]
    pub ship_list: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc12302 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12401 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12401 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12403 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc12403 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12405 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12405 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12407 {
    #[prost(message, repeated, tag = "1")]
    pub converted_list: Vec<PtOldLoverItem>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub rewarded_list: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub medal_list: Vec<PtLoveLetterMedal>,
    #[prost(message, repeated, tag = "4")]
    pub letter_list: Vec<PtShipLoveLetter>,
    #[prost(message, repeated, tag = "5")]
    pub converted_letter_list: Vec<PtShipLoveLetter>,
}

impl crate::packet::Required for Sc12407 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12409 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
}

impl crate::packet::Required for Sc12409 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12411 {
    #[prost(string, required, tag = "1")]
    pub content: String,
}

impl crate::packet::Required for Sc12411 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13000 {
    #[prost(uint32, required, tag = "1")]
    pub daily_repair_count: u32,
    #[prost(message, optional, tag = "2")]
    pub current_chapter: Option<Currentchapterinfo>,
}

impl crate::packet::Required for Sc13000 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13001 {
    #[prost(message, repeated, tag = "1")]
    pub chapter_list: Vec<Chapterinfo>,
    #[prost(message, optional, tag = "2")]
    pub react_chapter: Option<ReactchapterInfo>,
    #[prost(message, repeated, tag = "3")]
    pub fleet_list: Vec<FleetInfo>,
    #[prost(message, repeated, tag = "4")]
    pub chapter_auto_record_list: Vec<ChapterAutoRecord>,
    #[prost(message, repeated, tag = "5")]
    pub chapter_auto_ticket_list: Vec<ChapterAutoTicket>,
    #[prost(message, repeated, tag = "6")]
    pub chapter_auto_battle_list: Vec<ChapterAutoBattle>,
    #[prost(uint32, required, tag = "7")]
    pub oil: u32,
    #[prost(uint32, required, tag = "8")]
    pub time_acc: u32,
    #[prost(uint32, required, tag = "9")]
    pub extra_time_max: u32,
}

impl crate::packet::Required for Sc13001 {
    const REQUIRED: &'static [u32] = &[7, 8, 9];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13002 {
    #[prost(message, repeated, tag = "1")]
    pub collection_list: Vec<Collectioninfo>,
    #[prost(uint32, required, tag = "2")]
    pub max_team: u32,
}

impl crate::packet::Required for Sc13002 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc13004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "4")]
    pub new_collection: Vec<Collectioninfo>,
    #[prost(uint32, required, tag = "5")]
    pub is_cri: u32,
}

impl crate::packet::Required for Sc13006 {
    const REQUIRED: &'static [u32] = &[1, 2, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc13008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub collection_list: Vec<Collectioninfo>,
}

impl crate::packet::Required for Sc13010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13013 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub chapter_auto_battle_list: Vec<ChapterAutoBattle>,
}

impl crate::packet::Required for Sc13013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13015 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "3")]
    pub chapter_auto_ticket_list: Vec<ChapterAutoTicket>,
    #[prost(uint32, required, tag = "4")]
    pub oil: u32,
    #[prost(uint32, required, tag = "5")]
    pub seconds: u32,
    #[prost(uint32, required, tag = "6")]
    pub world_ap: u32,
    #[prost(uint32, required, tag = "7")]
    pub class_exp: u32,
}

impl crate::packet::Required for Sc13015 {
    const REQUIRED: &'static [u32] = &[1, 4, 5, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13017 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc13017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13019 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub chapter_auto_battle_list: Vec<ChapterAutoBattle>,
}

impl crate::packet::Required for Sc13019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13102 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub current_chapter: Option<Currentchapterinfo>,
}

impl crate::packet::Required for Sc13102 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13110 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub drop_ship_list: Vec<u32>,
}

impl crate::packet::Required for Sc13110 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13112 {
    #[prost(message, repeated, tag = "1")]
    pub fleet_list: Vec<FleetInfo>,
}

impl crate::packet::Required for Sc13112 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13201 {
    #[prost(message, repeated, tag = "1")]
    pub count_list: Vec<ExpeditionDailyCount>,
    #[prost(uint32, required, tag = "2")]
    pub elite_expedition_count: u32,
    #[prost(uint32, required, tag = "3")]
    pub escort_expedition_count: u32,
    #[prost(message, repeated, tag = "4")]
    pub chapter_count_list: Vec<ExpeditionDailyCount>,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub quick_expedition_list: Vec<u32>,
}

impl crate::packet::Required for Sc13201 {
    const REQUIRED: &'static [u32] = &[2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13302 {
    #[prost(message, repeated, tag = "1")]
    pub escort_info: Vec<EscortInfo>,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc13302 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13502 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc13502 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13504 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc13504 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13506 {
    #[prost(message, repeated, tag = "1")]
    pub remap_count_list: Vec<Remapcount>,
}

impl crate::packet::Required for Sc13506 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc13508 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc13508 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14001 {
    #[prost(message, repeated, tag = "1")]
    pub equip_list: Vec<Equipinfo>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_id_list: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub spweapon_list: Vec<Spweaponinfo>,
    #[prost(uint32, required, tag = "4")]
    pub spweapon_bag_size: u32,
}

impl crate::packet::Required for Sc14001 {
    const REQUIRED: &'static [u32] = &[4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14005 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14011 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14016 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14101 {
    #[prost(message, repeated, tag = "1")]
    pub equip_skin_list: Vec<Equipskininfo>,
}

impl crate::packet::Required for Sc14101 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14202 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14202 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14204 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14204 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14206 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub attr_temp_1: u32,
    #[prost(uint32, required, tag = "3")]
    pub attr_temp_2: u32,
}

impl crate::packet::Required for Sc14206 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14208 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc14208 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc14210 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub spweapon: Option<Spweaponinfo>,
}

impl crate::packet::Required for Sc14210 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc15001 {
    #[prost(message, repeated, tag = "1")]
    pub item_list: Vec<Iteminfo>,
    #[prost(message, repeated, tag = "2")]
    pub limit_list: Vec<Iteminfo>,
    #[prost(message, repeated, tag = "3")]
    pub item_misc_list: Vec<Itemmisc>,
}

impl crate::packet::Required for Sc15001 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc15003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc15003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc15007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc15007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc15009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc15009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc15011 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc15011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc15013 {
    #[prost(message, repeated, tag = "1")]
    pub ret_list: Vec<Sc15003>,
}

impl crate::packet::Required for Sc15013 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc16002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc16002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc16107 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub item_flash_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub good_list: Vec<GoodsInfo>,
}

impl crate::packet::Required for Sc16107 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc16200 {
    #[prost(message, repeated, tag = "1")]
    pub core_shop_list: Vec<Shopinfo>,
    #[prost(message, repeated, tag = "2")]
    pub blue_shop_list: Vec<Shopinfo>,
    #[prost(message, repeated, tag = "3")]
    pub normal_shop_list: Vec<Shopinfo>,
    #[prost(uint32, required, tag = "4")]
    pub month: u32,
}

impl crate::packet::Required for Sc16200 {
    const REQUIRED: &'static [u32] = &[4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc16202 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc16202 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc16206 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
}

impl crate::packet::Required for Sc16206 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17001 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub finish_list: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub progress_list: Vec<AchievementInfo>,
    #[prost(message, repeated, tag = "3")]
    pub ship_info_list: Vec<ShipStatisticsInfo>,
    #[prost(message, repeated, tag = "4")]
    pub ship_award_list: Vec<ShipStatisticsAward>,
    #[prost(uint32, required, tag = "5")]
    pub daily_discuss: u32,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub transform_list: Vec<u32>,
}

impl crate::packet::Required for Sc17001 {
    const REQUIRED: &'static [u32] = &[5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17004 {
    #[prost(message, required, tag = "1")]
    pub ship_info: ShipStatisticsInfo,
}

impl crate::packet::Required for Sc17004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17102 {
    #[prost(message, required, tag = "1")]
    pub ship_discuss: ShipDiscussInfo,
}

impl crate::packet::Required for Sc17102 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17104 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub ship_discuss: Option<ShipDiscussInfo>,
    #[prost(uint32, required, tag = "3")]
    pub need_level: u32,
}

impl crate::packet::Required for Sc17104 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17106 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17108 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17108 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17110 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17110 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17202 {
    #[prost(uint32, required, tag = "1")]
    pub daily_vote: u32,
    #[prost(uint32, required, tag = "2")]
    pub love_vote: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub daily_ship_list: Vec<u32>,
}

impl crate::packet::Required for Sc17202 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17204 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<Mulkeyvalue>,
}

impl crate::packet::Required for Sc17204 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17302 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, optional, tag = "2")]
    pub timestamp: Option<u32>,
    #[prost(message, repeated, tag = "3")]
    pub next: Vec<AchievementInfo>,
}

impl crate::packet::Required for Sc17302 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17402 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17402 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17502 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17502 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17504 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17504 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17506 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17506 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17508 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17508 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17510 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17510 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17512 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17512 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17514 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17514 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17602 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub infos: Vec<EqcodeShareInfo>,
    #[prost(message, repeated, tag = "3")]
    pub recent_infos: Vec<EqcodeShareInfo>,
}

impl crate::packet::Required for Sc17602 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17604 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17604 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17606 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17606 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc17608 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17608 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc18002 {
    #[prost(uint32, required, tag = "1")]
    pub score: u32,
    #[prost(uint32, required, tag = "2")]
    pub rank: u32,
    #[prost(uint32, required, tag = "3")]
    pub fight_count: u32,
    #[prost(uint32, required, tag = "4")]
    pub fight_count_reset_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub flash_target_count: u32,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub vanguard_ship_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub main_ship_id_list: Vec<u32>,
    #[prost(message, repeated, tag = "8")]
    pub target_list: Vec<Targetinfo>,
}

impl crate::packet::Required for Sc18002 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc18004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub target_list: Vec<Targetinfo>,
}

impl crate::packet::Required for Sc18004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc18009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc18009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc18103 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub arena_shop_list: Vec<Arenashop>,
}

impl crate::packet::Required for Sc18103 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc18105 {
    #[prost(message, required, tag = "1")]
    pub info: Targetinfo,
}

impl crate::packet::Required for Sc18105 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc18202 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<RankInfoP18>,
}

impl crate::packet::Required for Sc18202 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc18204 {
    #[prost(uint32, required, tag = "1")]
    pub point: u32,
    #[prost(uint32, required, tag = "2")]
    pub rank: u32,
}

impl crate::packet::Required for Sc18204 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19001 {
    #[prost(uint32, required, tag = "1")]
    pub lv: u32,
    #[prost(uint32, required, tag = "2")]
    pub food: u32,
    #[prost(uint32, required, tag = "3")]
    pub food_max_increase: u32,
    #[prost(uint32, required, tag = "4")]
    pub food_max_increase_count: u32,
    #[prost(message, repeated, tag = "5")]
    pub ship_list: Vec<ShipinfoInDorm>,
    #[prost(message, repeated, tag = "6")]
    pub furniture_id_list: Vec<Furnitureinfo>,
    #[prost(uint32, required, tag = "7")]
    pub floor_num: u32,
    #[prost(uint32, required, tag = "8")]
    pub exp_pos: u32,
    #[prost(message, repeated, tag = "9")]
    pub furniture_put_list: Vec<Furfloorputinfo>,
    #[prost(uint32, required, tag = "10")]
    pub next_timestamp: u32,
    #[prost(uint32, required, tag = "11")]
    pub load_exp: u32,
    #[prost(uint32, required, tag = "12")]
    pub load_food: u32,
    #[prost(uint32, required, tag = "13")]
    pub load_time: u32,
    #[prost(string, required, tag = "14")]
    pub name: String,
}

impl crate::packet::Required for Sc19001 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 7, 8, 10, 11, 12, 13, 14];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc19003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19005 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
}

impl crate::packet::Required for Sc19005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc19007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19010 {
    #[prost(message, repeated, tag = "1")]
    pub pop_list: Vec<PopInfo>,
}

impl crate::packet::Required for Sc19010 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc19012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc19014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19017 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc19017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19019 {
    #[prost(message, repeated, tag = "1")]
    pub theme_list: Vec<Dormtheme>,
}

impl crate::packet::Required for Sc19019 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc19021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc19023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19025 {
    #[prost(message, repeated, tag = "1")]
    pub furniture_put_list: Vec<Furfloorputinfo>,
    #[prost(message, optional, tag = "2")]
    pub visitor: Option<Visitor>,
}

impl crate::packet::Required for Sc19025 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19027 {
    #[prost(uint32, required, tag = "1")]
    pub exp: u32,
    #[prost(uint32, required, tag = "2")]
    pub food: u32,
    #[prost(uint32, required, tag = "3")]
    pub next_timestamp: u32,
}

impl crate::packet::Required for Sc19027 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19102 {
    #[prost(uint32, required, tag = "1")]
    pub lv: u32,
    #[prost(uint32, required, tag = "2")]
    pub food: u32,
    #[prost(uint32, required, tag = "3")]
    pub food_max_increase: u32,
    #[prost(uint32, required, tag = "4")]
    pub food_max_increase_count: u32,
    #[prost(message, repeated, tag = "5")]
    pub ship_list: Vec<ShipinfoInDorm>,
    #[prost(message, repeated, tag = "6")]
    pub furniture_id_list: Vec<Furnitureinfo>,
    #[prost(uint32, required, tag = "7")]
    pub floor_num: u32,
    #[prost(uint32, required, tag = "8")]
    pub exp_pos: u32,
    #[prost(message, repeated, tag = "9")]
    pub furniture_put_list: Vec<Furfloorputinfo>,
    #[prost(string, required, tag = "10")]
    pub name: String,
}

impl crate::packet::Required for Sc19102 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 7, 8, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19104 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(string, required, tag = "2")]
    pub access_id: String,
    #[prost(string, required, tag = "3")]
    pub access_secret: String,
    #[prost(uint32, required, tag = "4")]
    pub expire_time: u32,
    #[prost(string, required, tag = "5")]
    pub security_token: String,
}

impl crate::packet::Required for Sc19104 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19106 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub theme_list: Vec<Dormtheme>,
}

impl crate::packet::Required for Sc19106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19108 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub theme_list: Vec<Dormtheme>,
}

impl crate::packet::Required for Sc19108 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19110 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19110 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19112 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19112 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19114 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
    #[prost(message, required, tag = "2")]
    pub theme: Dormtheme,
    #[prost(bool, required, tag = "3")]
    pub has_fav: bool,
    #[prost(bool, required, tag = "4")]
    pub has_like: bool,
}

impl crate::packet::Required for Sc19114 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19116 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
    #[prost(message, repeated, tag = "2")]
    pub theme_profile_list: Vec<DormthemeProfile>,
}

impl crate::packet::Required for Sc19116 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19118 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
    #[prost(string, repeated, tag = "2", packed = "false")]
    pub theme_id_list: Vec<String>,
}

impl crate::packet::Required for Sc19118 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19120 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19120 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19122 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19122 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19124 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19124 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19126 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19126 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19128 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19128 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19130 {
    #[prost(int32, required, tag = "1")]
    pub result: i32,
}

impl crate::packet::Required for Sc19130 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc19132 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<ThemeMd5>,
}

impl crate::packet::Required for Sc19132 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20001 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<Taskinfo>,
}

impl crate::packet::Required for Sc20001 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20002 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<TaskProgress>,
}

impl crate::packet::Required for Sc20002 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20003 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<TaskAdd>,
}

impl crate::packet::Required for Sc20003 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc20006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub task: Option<TaskAdd>,
}

impl crate::packet::Required for Sc20008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc20010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20012 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub id_list: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc20012 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc20014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20017 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc20017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20101 {
    #[prost(message, required, tag = "1")]
    pub info: WeeklyInfo,
}

impl crate::packet::Required for Sc20101 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20102 {
    #[prost(message, repeated, tag = "1")]
    pub task: Vec<WeeklyTask>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20107 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub next: Option<WeeklyTask>,
}

impl crate::packet::Required for Sc20107 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20109 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub pt: u32,
    #[prost(message, repeated, tag = "3")]
    pub next: Vec<WeeklyTask>,
}

impl crate::packet::Required for Sc20109 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20111 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc20111 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20201 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<ActTaskInitList>,
}

impl crate::packet::Required for Sc20201 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20202 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<ActTaskList>,
}

impl crate::packet::Required for Sc20202 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20203 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<ActTaskList>,
}

impl crate::packet::Required for Sc20203 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20204 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<ActTaskList>,
}

impl crate::packet::Required for Sc20204 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20206 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc20206 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20208 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc20208 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc20210 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc20210 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21001 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21001 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21005 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
}

impl crate::packet::Required for Sc21005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub item_list: Vec<PbIslandItem>,
}

impl crate::packet::Required for Sc21007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(string, required, tag = "2")]
    pub invite_code: String,
}

impl crate::packet::Required for Sc21009 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21011 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21013 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
}

impl crate::packet::Required for Sc21013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21015 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub item_list: Vec<PbIslandItem>,
}

impl crate::packet::Required for Sc21015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21017 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub shop_info: Option<PbShop>,
}

impl crate::packet::Required for Sc21017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21019 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub shop_info: Option<PbShop>,
}

impl crate::packet::Required for Sc21021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21025 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, optional, tag = "3")]
    pub season_review: Option<PbIslandSeasonReview>,
    #[prost(message, optional, tag = "4")]
    pub order_sys: Option<PbIslandOrderSystem>,
}

impl crate::packet::Required for Sc21025 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21027 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "3")]
    pub ship_list: Vec<PbIslandShip>,
}

impl crate::packet::Required for Sc21027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21031 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub remove_task_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub remove_task_finish: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub task_list: Vec<PbTask>,
    #[prost(message, repeated, tag = "4")]
    pub task_list_random: Vec<PbTaskRandom>,
}

impl crate::packet::Required for Sc21031 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21033 {
    #[prost(message, repeated, tag = "1")]
    pub task_list: Vec<PbTask>,
}

impl crate::packet::Required for Sc21033 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21035 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21035 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21037 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub task_list: Vec<PbTask>,
}

impl crate::packet::Required for Sc21037 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21039 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21039 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21040 {
    #[prost(message, repeated, tag = "1")]
    pub task_list: Vec<PbTask>,
}

impl crate::packet::Required for Sc21040 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21042 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21042 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21051 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21051 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21061 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub fish_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub weight: u32,
    #[prost(uint32, required, tag = "4")]
    pub gold_state: u32,
}

impl crate::packet::Required for Sc21061 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21063 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21063 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21065 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21065 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21067 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21067 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21201 {
    #[prost(message, required, tag = "1")]
    pub island: PbIsland,
    #[prost(message, required, tag = "2")]
    pub player_position: PbPlayerPosRecord,
}

impl crate::packet::Required for Sc21201 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21203 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub player_list: Vec<PbPlayer>,
    #[prost(uint32, required, tag = "3")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub pos: u32,
    #[prost(uint32, required, tag = "5")]
    pub cd: u32,
}

impl crate::packet::Required for Sc21203 {
    const REQUIRED: &'static [u32] = &[1, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21205 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21205 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21210 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21210 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21214 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub object_list: Vec<PbObject>,
    #[prost(message, repeated, tag = "3")]
    pub gather_list: Vec<PbIslandWildGather>,
    #[prost(message, repeated, tag = "4")]
    pub fragment_list: Vec<PbIslandCollectFragment>,
    #[prost(message, repeated, tag = "5")]
    pub npc_list: Vec<PbIslandNpc>,
}

impl crate::packet::Required for Sc21214 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21231 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21231 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21241 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21241 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21242 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(message, required, tag = "2")]
    pub today_price: PbTreHistoryPrice,
}

impl crate::packet::Required for Sc21242 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21244 {
    #[prost(message, required, tag = "1")]
    pub today_price: PbTreHistoryPrice,
    #[prost(uint32, required, tag = "2")]
    pub island_lv: u32,
}

impl crate::packet::Required for Sc21244 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21246 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21246 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21301 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21301 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21303 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21303 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21306 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21306 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21308 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21308 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21311 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21311 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21313 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21313 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21314 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub gift_count: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub gift_visitor: Vec<u32>,
    #[prost(uint32, required, tag = "4")]
    pub gift_timestamp: u32,
    #[prost(uint32, required, tag = "5")]
    pub cmd: u32,
}

impl crate::packet::Required for Sc21314 {
    const REQUIRED: &'static [u32] = &[1, 2, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21316 {
    #[prost(message, repeated, tag = "1")]
    pub gift_list: Vec<Kvdata2>,
}

impl crate::packet::Required for Sc21316 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21318 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21318 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21320 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21320 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21322 {
    #[prost(message, repeated, tag = "1")]
    pub theme_list: Vec<PbPlacementTheme>,
}

impl crate::packet::Required for Sc21322 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21324 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(string, required, tag = "2")]
    pub tip: String,
}

impl crate::packet::Required for Sc21324 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21325 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub user_id: u32,
    #[prost(string, required, tag = "3")]
    pub content: String,
}

impl crate::packet::Required for Sc21325 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21327 {
    #[prost(string, required, tag = "1")]
    pub name: String,
    #[prost(string, required, tag = "2")]
    pub picture: String,
    #[prost(string, required, tag = "3")]
    pub visit_word: String,
    #[prost(uint32, required, tag = "4")]
    pub lv: u32,
    #[prost(uint32, required, tag = "5")]
    pub social_flag: u32,
    #[prost(uint32, required, tag = "6")]
    pub label_view_flag: u32,
    #[prost(message, repeated, tag = "7")]
    pub label_list: Vec<PbIslandLabel>,
    #[prost(uint32, repeated, tag = "8", packed = "false")]
    pub achieve_list: Vec<u32>,
    #[prost(uint32, required, tag = "9")]
    pub achieve_num: u32,
    #[prost(uint32, required, tag = "10")]
    pub visit_num: u32,
    #[prost(uint32, required, tag = "11")]
    pub good_num: u32,
    #[prost(uint32, required, tag = "12")]
    pub ship_num: u32,
    #[prost(uint32, required, tag = "13")]
    pub book_num: u32,
    #[prost(uint32, required, tag = "14")]
    pub label_flag: u32,
    #[prost(uint32, required, tag = "15")]
    pub good_flag: u32,
    #[prost(uint32, required, tag = "16")]
    pub white_flag: u32,
    #[prost(uint32, required, tag = "17")]
    pub black_flag: u32,
}

impl crate::packet::Required for Sc21327 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14, 15, 16, 17];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21329 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21329 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21331 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21331 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21333 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21333 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21335 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21335 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21337 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21337 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21339 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21339 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21341 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21341 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21342 {
    #[prost(message, repeated, tag = "1")]
    pub item_list: Vec<PbIslandItem>,
}

impl crate::packet::Required for Sc21342 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21344 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21344 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21346 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub collect_list: Vec<PbBookCollect>,
}

impl crate::packet::Required for Sc21346 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21348 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21348 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21402 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub slot: PbIslandOrderSlot,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21402 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21404 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub slot: PbIslandOrderSlot,
}

impl crate::packet::Required for Sc21404 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21406 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21406 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21407 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(message, required, tag = "2")]
    pub order_info: PbIslandOrderSlot,
}

impl crate::packet::Required for Sc21407 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21409 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub slot: PbIslandOrderShipSlot,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "4")]
    pub appoint_list: Vec<PbShipOrderAppoint>,
}

impl crate::packet::Required for Sc21409 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21411 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21411 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21413 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21413 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21415 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21415 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21417 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub get_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21417 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21419 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub trade_data: PbIslandTrade,
    #[prost(message, repeated, tag = "3")]
    pub ship_power: Vec<PbIslandShipPower>,
}

impl crate::packet::Required for Sc21419 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21421 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "3")]
    pub event_add: u32,
    #[prost(uint32, required, tag = "4")]
    pub event_id: u32,
}

impl crate::packet::Required for Sc21421 {
    const REQUIRED: &'static [u32] = &[1, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21424 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21424 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21426 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21426 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21428 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub time_list: Vec<u32>,
}

impl crate::packet::Required for Sc21428 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21430 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub next_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub appoint_list: Vec<PbShipOrderAppoint>,
    #[prost(message, optional, tag = "4")]
    pub slot: Option<PbIslandOrderShipSlot>,
}

impl crate::packet::Required for Sc21430 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21432 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub appoint: PbShipOrderAppoint,
}

impl crate::packet::Required for Sc21432 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21502 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_power: u32,
    #[prost(message, required, tag = "3")]
    pub ship_appoint: PbIslandShipAppoint,
}

impl crate::packet::Required for Sc21502 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21504 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub cur_energy: u32,
    #[prost(uint32, required, tag = "4")]
    pub add_exp: u32,
    #[prost(uint32, required, tag = "5")]
    pub recover_time: u32,
    #[prost(message, repeated, tag = "6")]
    pub award: Vec<PbIslandAppointAreaAward>,
    #[prost(uint32, required, tag = "7")]
    pub return_num: u32,
}

impl crate::packet::Required for Sc21504 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21506 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "3")]
    pub get_times: u32,
    #[prost(uint32, required, tag = "4")]
    pub pt_award: u32,
    #[prost(uint32, required, tag = "5")]
    pub formula_id: u32,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub rest_time_list: Vec<u32>,
    #[prost(uint32, required, tag = "7")]
    pub start_time: u32,
}

impl crate::packet::Required for Sc21506 {
    const REQUIRED: &'static [u32] = &[1, 3, 4, 5, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21508 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub refresh_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21508 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21510 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub hand_list: Vec<PbIslandHandArea>,
}

impl crate::packet::Required for Sc21510 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21512 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21512 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21517 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21517 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21521 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21521 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21523 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21523 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21525 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21525 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21527 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21527 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21530 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21530 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21532 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21532 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21534 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21534 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21538 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub cost_time_list: Vec<u32>,
    #[prost(message, repeated, tag = "9")]
    pub times_extra: Vec<PbIslandPartEffect>,
}

impl crate::packet::Required for Sc21538 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21540 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "3")]
    pub ship_list: Vec<PbGatherShip>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub gather_list: Vec<u32>,
    #[prost(message, repeated, tag = "5")]
    pub build_refresh: Vec<PbBuildRefresh>,
    #[prost(uint32, required, tag = "6")]
    pub cost_gold: u32,
}

impl crate::packet::Required for Sc21540 {
    const REQUIRED: &'static [u32] = &[1, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21542 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub gather_list: Vec<PbIslandWildGather>,
}

impl crate::packet::Required for Sc21542 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21602 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21602 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21604 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21604 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21606 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21606 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21608 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub add_exp: u32,
}

impl crate::packet::Required for Sc21608 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21610 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub ship: PbIslandShip,
}

impl crate::packet::Required for Sc21610 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21612 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21612 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21614 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21614 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21618 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21618 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21620 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21620 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21622 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21622 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21625 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21625 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21627 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub cap_list: Vec<PbCapState>,
}

impl crate::packet::Required for Sc21627 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21629 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21629 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21631 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc21631 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21701 {
    #[prost(uint32, required, tag = "1")]
    pub island_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub player_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub target_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub action_id: u32,
}

impl crate::packet::Required for Sc21701 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc21703 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc21703 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22001 {
    #[prost(uint32, required, tag = "1")]
    pub oil_well_level: u32,
    #[prost(uint32, required, tag = "2")]
    pub oil_well_lv_up_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub gold_well_level: u32,
    #[prost(uint32, required, tag = "4")]
    pub gold_well_lv_up_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub class_lv: u32,
    #[prost(uint32, required, tag = "6")]
    pub class_lv_up_time: u32,
    #[prost(message, required, tag = "7")]
    pub class: NavalacademyClass,
    #[prost(message, repeated, tag = "8")]
    pub skill_class_list: Vec<SkillClass>,
    #[prost(uint32, required, tag = "9")]
    pub skill_class_num: u32,
    #[prost(uint32, required, tag = "10")]
    pub daily_finish_buff_cnt: u32,
}

impl crate::packet::Required for Sc22001 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 9, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp_in_well: u32,
}

impl crate::packet::Required for Sc22010 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc22012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22013 {
    #[prost(uint32, required, tag = "1")]
    pub proficiency: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp_in_well: u32,
}

impl crate::packet::Required for Sc22013 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22015 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc22015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22102 {
    #[prost(message, required, tag = "1")]
    pub street: Shoppingstreet,
}

impl crate::packet::Required for Sc22102 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22202 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub class_info: Option<SkillClass>,
}

impl crate::packet::Required for Sc22202 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22204 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, optional, tag = "2")]
    pub exp: Option<u32>,
}

impl crate::packet::Required for Sc22204 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22300 {
    #[prost(message, repeated, tag = "1")]
    pub handbooks: Vec<Tuthandbook>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub finished_task_ids: Vec<u32>,
}

impl crate::packet::Required for Sc22300 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22303 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc22303 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc22305 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc22305 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23002 {
    #[prost(message, repeated, tag = "1")]
    pub room_list: Vec<PtgcRoomSimple>,
}

impl crate::packet::Required for Sc23002 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub room: Option<PtgcRoom>,
}

impl crate::packet::Required for Sc23004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub room: Option<PtgcRoom>,
    #[prost(uint32, optional, tag = "3")]
    pub cd: Option<u32>,
}

impl crate::packet::Required for Sc23006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub room: Option<PtgcRoom>,
    #[prost(uint32, optional, tag = "3")]
    pub cd: Option<u32>,
}

impl crate::packet::Required for Sc23008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23012 {
    #[prost(uint32, required, tag = "1")]
    pub time: u32,
}

impl crate::packet::Required for Sc23012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23016 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23018 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23020 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23022 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23024 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(string, required, tag = "2")]
    pub tip: String,
}

impl crate::packet::Required for Sc23024 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23026 {
    #[prost(message, repeated, tag = "1")]
    pub rank_list: Vec<PtgcPlayerRank>,
}

impl crate::packet::Required for Sc23026 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23028 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23028 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23030 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23030 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23098 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(string, required, tag = "3")]
    pub content: String,
}

impl crate::packet::Required for Sc23098 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23102 {
    #[prost(uint32, required, tag = "1")]
    pub real_card: u32,
    #[prost(message, repeated, tag = "2")]
    pub card_list: Vec<PtgcCheatBarCard>,
    #[prost(uint32, required, tag = "3")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub auto_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub turn_num: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23105 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub user_id: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub return_list: Vec<u32>,
    #[prost(uint32, required, tag = "4")]
    pub next_user_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub next_type: u32,
    #[prost(uint32, required, tag = "6")]
    pub auto_time: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23115 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub state: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23111 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs23111 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23112 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23112 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23104 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23104 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23107 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub player_list: Vec<PtgcCheatBarPlayer>,
    #[prost(uint32, required, tag = "3")]
    pub real_card: u32,
    #[prost(message, repeated, tag = "4")]
    pub card_list: Vec<PtgcCheatBarCard>,
    #[prost(uint32, required, tag = "5")]
    pub card_num: u32,
    #[prost(uint32, required, tag = "6")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "7")]
    pub opt_type: u32,
    #[prost(uint32, required, tag = "8")]
    pub auto_time: u32,
    #[prost(uint32, required, tag = "9")]
    pub turn_num: u32,
    #[prost(uint32, required, tag = "10")]
    pub room_type: u32,
    #[prost(message, repeated, tag = "11")]
    pub out_player_list: Vec<PtgcCheatBarPlayer>,
}

impl crate::packet::Required for Sc23107 {
    const REQUIRED: &'static [u32] = &[1, 3, 5, 6, 7, 8, 9, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23114 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23114 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23400 {
    #[prost(message, repeated, tag = "1")]
    pub player_list: Vec<PtgcBidKingPlayer>,
    #[prost(uint32, required, tag = "2")]
    pub line: u32,
}

impl crate::packet::Required for Sc23400 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23403 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub public_event_effect: PtgcBidKingEventEffect,
}

impl crate::packet::Required for Sc23403 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23406 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23406 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23410 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23410 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23414 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23414 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23415 {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub expression_id: u32,
}

impl crate::packet::Required for Sc23415 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23417 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23417 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23419 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23419 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23421 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub timestamp: u32,
}

impl crate::packet::Required for Sc23421 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23423 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub item_list: Vec<PtgcBidKingItem>,
    #[prost(uint32, required, tag = "3")]
    pub line: u32,
}

impl crate::packet::Required for Sc23423 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23425 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23425 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23427 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23427 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23429 {
    #[prost(uint32, required, tag = "1")]
    pub state: u32,
}

impl crate::packet::Required for Sc23429 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23431 {
    #[prost(uint32, required, tag = "1")]
    pub gold: u32,
    #[prost(uint32, required, tag = "2")]
    pub buy_num: u32,
    #[prost(uint32, required, tag = "3")]
    pub max_profit: u32,
    #[prost(int32, required, tag = "4")]
    pub acc_profit: i32,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub item_list: Vec<u32>,
    #[prost(uint32, required, tag = "6")]
    pub acc_buy_price: u32,
    #[prost(uint32, required, tag = "7")]
    pub pre_buy_state: u32,
    #[prost(uint32, required, tag = "8")]
    pub pre_timestamp: u32,
    #[prost(uint32, required, tag = "9")]
    pub match_time: u32,
    #[prost(uint32, required, tag = "10")]
    pub is_forbidden: u32,
    #[prost(uint32, required, tag = "11")]
    pub game_num: u32,
    #[prost(uint32, required, tag = "12")]
    pub inactive_num: u32,
    #[prost(uint32, required, tag = "13")]
    pub inactive_state: u32,
    #[prost(uint32, required, tag = "14")]
    pub back_forbidden: u32,
    #[prost(uint32, required, tag = "15")]
    pub acc_item_price: u32,
    #[prost(uint32, required, tag = "16")]
    pub get_relief_num: u32,
}

impl crate::packet::Required for Sc23431 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc24003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc24003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc24005 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub current_challenge: Challengeinfo,
    #[prost(message, repeated, tag = "3")]
    pub user_challenge: Vec<Userchallengeinfo>,
}

impl crate::packet::Required for Sc24005 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc24012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc24012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc24021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub times: Vec<Kvdata>,
    #[prost(message, repeated, tag = "3")]
    pub awards: Vec<Kvdata>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub pass_ids: Vec<u32>,
}

impl crate::packet::Required for Sc24021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc24023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc24023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25001 {
    #[prost(message, repeated, tag = "1")]
    pub commanders: Vec<Commanderinfo>,
    #[prost(message, repeated, tag = "2")]
    pub r#box: Vec<Commanderboxinfo>,
    #[prost(uint32, required, tag = "3")]
    pub usage_count: u32,
    #[prost(message, repeated, tag = "4")]
    pub presets: Vec<Presetfleet>,
}

impl crate::packet::Required for Sc25001 {
    const REQUIRED: &'static [u32] = &[3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub r#box: Commanderboxinfo,
}

impl crate::packet::Required for Sc25003 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25005 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub commander: Commanderinfo,
    #[prost(uint32, required, tag = "3")]
    pub finish_time: u32,
}

impl crate::packet::Required for Sc25005 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25011 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub abilityid: Vec<u32>,
}

impl crate::packet::Required for Sc25011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25013 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25015 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25017 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25019 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub awards: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc25019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25025 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25025 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25027 {
    #[prost(uint32, required, tag = "1")]
    pub level: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
    #[prost(message, repeated, tag = "3")]
    pub slots: Vec<Commanderhomeslot>,
    #[prost(uint32, required, tag = "4")]
    pub clean: u32,
}

impl crate::packet::Required for Sc25027 {
    const REQUIRED: &'static [u32] = &[1, 2, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25029 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
    #[prost(uint32, required, tag = "3")]
    pub exp: u32,
    #[prost(message, repeated, tag = "4")]
    pub awards: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "5")]
    pub op_time: u32,
}

impl crate::packet::Required for Sc25029 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25031 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
    #[prost(uint32, required, tag = "3")]
    pub commander_level: u32,
    #[prost(uint32, required, tag = "4")]
    pub commander_exp: u32,
}

impl crate::packet::Required for Sc25031 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25033 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25033 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25035 {
    #[prost(message, repeated, tag = "1")]
    pub box_list: Vec<Commanderboxinfo>,
}

impl crate::packet::Required for Sc25035 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25038 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc25038 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc25039 {
    #[prost(message, repeated, tag = "1")]
    pub commander_list: Vec<Commanderinfo>,
}

impl crate::packet::Required for Sc25039 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26001 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub cell_list: Vec<Cellsinfo>,
    #[prost(message, repeated, tag = "3")]
    pub color_list: Vec<Colorinfo>,
    #[prost(message, repeated, tag = "4")]
    pub award_list: Vec<Awardinfo>,
    #[prost(uint32, required, tag = "5")]
    pub start_time: u32,
}

impl crate::packet::Required for Sc26001 {
    const REQUIRED: &'static [u32] = &[1, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc26003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26005 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc26005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc26007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26022 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub register_date: u32,
    #[prost(string, required, tag = "3")]
    pub guild_name: String,
    #[prost(uint32, required, tag = "4")]
    pub chapter_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub marry_number: u32,
    #[prost(uint32, required, tag = "6")]
    pub medal_number: u32,
    #[prost(uint32, required, tag = "7")]
    pub furniture_number: u32,
    #[prost(uint32, required, tag = "8")]
    pub furniture_worth: u32,
    #[prost(uint32, required, tag = "9")]
    pub character_id: u32,
    #[prost(uint32, required, tag = "10")]
    pub first_lady_id: u32,
    #[prost(string, required, tag = "11")]
    pub first_lady_name: String,
    #[prost(uint32, required, tag = "12")]
    pub first_lady_time: u32,
    #[prost(uint32, required, tag = "13")]
    pub first_online: u32,
    #[prost(uint32, required, tag = "14")]
    pub world_max_task: u32,
    #[prost(uint32, required, tag = "15")]
    pub collect_num: u32,
    #[prost(uint32, required, tag = "16")]
    pub combat: u32,
    #[prost(uint32, required, tag = "17")]
    pub ship_num_total: u32,
    #[prost(uint32, required, tag = "18")]
    pub ship_num_120: u32,
    #[prost(uint32, required, tag = "19")]
    pub ship_num_125: u32,
    #[prost(uint32, required, tag = "20")]
    pub love200_num: u32,
    #[prost(uint32, required, tag = "21")]
    pub skin_num: u32,
    #[prost(uint32, required, tag = "22")]
    pub skin_ship_num: u32,
}

impl crate::packet::Required for Sc26022 {
    const REQUIRED: &'static [u32] = &[
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
    ];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26032 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub boss_hp: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub milestones: Vec<u32>,
    #[prost(uint32, required, tag = "4")]
    pub death: u32,
}

impl crate::packet::Required for Sc26032 {
    const REQUIRED: &'static [u32] = &[1, 2, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26042 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub stop_time: u32,
    #[prost(message, repeated, tag = "4")]
    pub goods: Vec<ActGoodsInfo>,
}

impl crate::packet::Required for Sc26042 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26044 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc26044 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26052 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub items: Vec<Kvdata>,
    #[prost(message, repeated, tag = "3")]
    pub recipes: Vec<Kvdata>,
    #[prost(message, repeated, tag = "4")]
    pub slots: Vec<BuffSlot>,
}

impl crate::packet::Required for Sc26052 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26054 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc26054 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26056 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc26056 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26061 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub info: Option<NinjaInfo>,
}

impl crate::packet::Required for Sc26061 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26063 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub adjust: NinjaAdjust,
}

impl crate::packet::Required for Sc26063 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26065 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub adjust: NinjaAdjust,
}

impl crate::packet::Required for Sc26065 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26067 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub adjust: NinjaAdjust,
}

impl crate::packet::Required for Sc26067 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26069 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub summary: NinjaSummary,
}

impl crate::packet::Required for Sc26069 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26071 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub adjust: NinjaAdjust,
}

impl crate::packet::Required for Sc26071 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26073 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub adjust: Option<NinjaAdjust>,
}

impl crate::packet::Required for Sc26073 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26082 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub boss_list: Vec<Boss4th>,
}

impl crate::packet::Required for Sc26082 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26102 {
    #[prost(message, repeated, tag = "1")]
    pub hubs: Vec<Minigamehub>,
}

impl crate::packet::Required for Sc26102 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26104 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub award_list: Vec<Dropinfo>,
    #[prost(message, optional, tag = "3")]
    pub hub: Option<Minigamehub>,
    #[prost(message, optional, tag = "4")]
    pub data: Option<Minigamedata>,
}

impl crate::packet::Required for Sc26104 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26107 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(message, repeated, tag = "2")]
    pub item_list: Vec<PbActivityItem>,
}

impl crate::packet::Required for Sc26107 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26109 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(message, repeated, tag = "2")]
    pub node_list: Vec<PbIslandNode>,
}

impl crate::packet::Required for Sc26109 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26112 {
    #[prost(message, repeated, tag = "1")]
    pub ranks: Vec<Friendscore>,
}

impl crate::packet::Required for Sc26112 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26120 {
    #[prost(uint32, required, tag = "1")]
    pub weekly_free: u32,
    #[prost(uint32, required, tag = "2")]
    pub monthly_ticket: u32,
    #[prost(message, repeated, tag = "3")]
    pub rooms: Vec<Gameroom>,
    #[prost(uint32, required, tag = "4")]
    pub pay_coin_count: u32,
    #[prost(uint32, required, tag = "5")]
    pub first_enter: u32,
}

impl crate::packet::Required for Sc26120 {
    const REQUIRED: &'static [u32] = &[1, 2, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26123 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc26123 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26125 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc26125 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26127 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc26127 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26129 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc26129 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26151 {
    #[prost(message, repeated, tag = "1")]
    pub goods: Vec<GoodsInfo>,
    #[prost(uint32, required, tag = "2")]
    pub next_flash_time: u32,
}

impl crate::packet::Required for Sc26151 {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26153 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc26153 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26155 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub next_flash_time: Vec<u32>,
}

impl crate::packet::Required for Sc26155 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26157 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(message, repeated, tag = "2")]
    pub party_roles: Vec<PPartyRole>,
    #[prost(message, repeated, tag = "3")]
    pub special_roles: Vec<PSpecialRole>,
    #[prost(uint32, optional, tag = "4")]
    pub refresh_time: Option<u32>,
}

impl crate::packet::Required for Sc26157 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26159 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(uint32, optional, tag = "2")]
    pub refresh_time: Option<u32>,
    #[prost(message, repeated, tag = "3")]
    pub party_roles: Vec<PPartyRole>,
}

impl crate::packet::Required for Sc26159 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc26161 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc26161 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27001 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub child: ChildInfo,
}

impl crate::packet::Required for Sc27001 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub plan_results: Vec<ChildPlanResult>,
    #[prost(message, repeated, tag = "3")]
    pub events: Vec<ChildPlanCell>,
}

impl crate::packet::Required for Sc27003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27005 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<ChildDrop>,
    #[prost(message, repeated, tag = "3")]
    pub event_drops: Vec<ChildDrop>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub events: Vec<u32>,
    #[prost(uint32, required, tag = "5")]
    pub branch_id: u32,
}

impl crate::packet::Required for Sc27005 {
    const REQUIRED: &'static [u32] = &[1, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<ChildDrop>,
}

impl crate::packet::Required for Sc27007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27011 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub endings: Vec<u32>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub qualifieds: Vec<u32>,
}

impl crate::packet::Required for Sc27011 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27013 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub plans: Vec<ChildPlanCell>,
}

impl crate::packet::Required for Sc27013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27015 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub events: Vec<u32>,
}

impl crate::packet::Required for Sc27015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27017 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<ChildDrop>,
}

impl crate::packet::Required for Sc27017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27020 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27024 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub awards: Vec<ChildDrop>,
}

impl crate::packet::Required for Sc27024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27028 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<ChildDrop>,
}

impl crate::packet::Required for Sc27028 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27030 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27030 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27032 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27032 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27034 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<ChildDrop>,
}

impl crate::packet::Required for Sc27034 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27036 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<ChildDrop>,
}

impl crate::packet::Required for Sc27036 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27038 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27038 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27040 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27040 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27042 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27042 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27044 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub shop_data: ChildShopData,
}

impl crate::packet::Required for Sc27044 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27046 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub opts: Vec<ChildSiteOption>,
}

impl crate::packet::Required for Sc27046 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27048 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27048 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc27050 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc27050 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28000 {
    #[prost(message, repeated, tag = "1")]
    pub gifts: Vec<ApartmentGift>,
    #[prost(message, repeated, tag = "2")]
    pub ships: Vec<ApartmentShip>,
    #[prost(message, repeated, tag = "3")]
    pub gift_daily: Vec<ApartmentGiftShop>,
    #[prost(message, repeated, tag = "4")]
    pub gift_permanent: Vec<ApartmentGiftShop>,
    #[prost(message, repeated, tag = "5")]
    pub furniture_daily: Vec<ApartmentGiftShop>,
    #[prost(message, repeated, tag = "6")]
    pub furniture_permanent: Vec<ApartmentGiftShop>,
    #[prost(uint32, required, tag = "7")]
    pub daily_vigor_max: u32,
    #[prost(message, repeated, tag = "8")]
    pub rooms: Vec<ApartmentRoom>,
    #[prost(message, repeated, tag = "9")]
    pub ins: Vec<ApartmentIns>,
}

impl crate::packet::Required for Sc28000 {
    const REQUIRED: &'static [u32] = &[7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub room: ApartmentRoom,
    #[prost(message, repeated, tag = "3")]
    pub ins: Vec<ApartmentIns>,
}

impl crate::packet::Required for Sc28002 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc28006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28016 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc28016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28018 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28020 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28022 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28022 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28024 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28025 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<ActInfo>,
}

impl crate::packet::Required for Sc28025 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28027 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28029 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc28029 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28031 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28031 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28033 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28033 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28035 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28035 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28037 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28037 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc28039 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc28039 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub tb: Tbinfo,
    #[prost(message, required, tag = "3")]
    pub permanent: Tbpermanent,
}

impl crate::packet::Required for Sc29002 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub endings: Vec<u32>,
}

impl crate::packet::Required for Sc29004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc29006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub tb: Tbinfo,
}

impl crate::packet::Required for Sc29008 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc29010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
}

impl crate::packet::Required for Sc29012 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29014 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29016 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub chats: Vec<u32>,
}

impl crate::packet::Required for Sc29016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29018 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29018 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29020 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub talents: Vec<u32>,
}

impl crate::packet::Required for Sc29020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29022 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub talent: u32,
}

impl crate::packet::Required for Sc29022 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29024 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29024 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29026 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29026 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29028 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29028 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29031 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub next_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29031 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29033 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub fsm: Tbfsm,
}

impl crate::packet::Required for Sc29033 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29041 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub plans: Vec<Kvdata>,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29041 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29043 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29043 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29045 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc29045 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29047 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29047 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29049 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
    #[prost(message, required, tag = "3")]
    pub res: Tbres,
}

impl crate::packet::Required for Sc29049 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29051 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29051 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29061 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub fsm_site: Option<Tbfsmcachesite>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub characters: Vec<u32>,
    #[prost(message, required, tag = "4")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29061 {
    const REQUIRED: &'static [u32] = &[1, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29063 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29063 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29065 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29065 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29067 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29067 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29069 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29069 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29071 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc29071 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29073 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub shops: Vec<u32>,
}

impl crate::packet::Required for Sc29073 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29091 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub first_node: u32,
    #[prost(message, required, tag = "3")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29091 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29093 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub tb: Tbinfo,
}

impl crate::packet::Required for Sc29093 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29102 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29102 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29104 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29104 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29106 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub cache: Option<Tbfsmcachenin1>,
}

impl crate::packet::Required for Sc29106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29108 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub cache: Option<Tbfsmcachenin1>,
}

impl crate::packet::Required for Sc29108 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29121 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29121 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29123 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub drop: Tbdrops,
}

impl crate::packet::Required for Sc29123 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29125 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc29125 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc29127 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub fsm: Option<Tbfsm>,
}

impl crate::packet::Required for Sc29127 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30001 {
    #[prost(uint32, required, tag = "1")]
    pub unread_number: u32,
    #[prost(uint32, required, tag = "2")]
    pub total_number: u32,
}

impl crate::packet::Required for Sc30001 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30003 {
    #[prost(message, repeated, tag = "1")]
    pub mail_list: Vec<MailInfo>,
}

impl crate::packet::Required for Sc30003 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30005 {
    #[prost(message, repeated, tag = "1")]
    pub mail_list: Vec<MailSimpleInfo>,
}

impl crate::packet::Required for Sc30005 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub mail_id_list: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "4")]
    pub unread_number: u32,
}

impl crate::packet::Required for Sc30007 {
    const REQUIRED: &'static [u32] = &[1, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30009 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc30009 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30011 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc30011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30013 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc30013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30015 {
    #[prost(message, repeated, tag = "2")]
    pub mail_title_list: Vec<MailTitle>,
}

impl crate::packet::Required for Sc30015 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30017 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub years: Vec<u32>,
}

impl crate::packet::Required for Sc30017 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30019 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc30019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30101 {
    #[prost(uint32, required, tag = "1")]
    pub number: u32,
    #[prost(uint32, required, tag = "2")]
    pub max_timestamp: u32,
}

impl crate::packet::Required for Sc30101 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30103 {
    #[prost(message, repeated, tag = "1")]
    pub time_reward_list: Vec<TimeRewardInfo>,
}

impl crate::packet::Required for Sc30103 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc30105 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "3")]
    pub number: u32,
    #[prost(uint32, required, tag = "4")]
    pub max_timestamp: u32,
}

impl crate::packet::Required for Sc30105 {
    const REQUIRED: &'static [u32] = &[1, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33001 {
    #[prost(message, optional, tag = "1")]
    pub world: Option<Worldinfo>,
    #[prost(uint32, required, tag = "2")]
    pub is_world_open: u32,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub port_list: Vec<u32>,
    #[prost(uint32, required, tag = "4")]
    pub camp: u32,
    #[prost(message, repeated, tag = "5")]
    pub target_list: Vec<Worldtarget>,
    #[prost(message, repeated, tag = "6")]
    pub target_fetch_list: Vec<WorldtargetFetch>,
    #[prost(message, required, tag = "7")]
    pub count_info: Countinfo,
    #[prost(message, repeated, tag = "8")]
    pub out_shop_buy_list: Vec<GoodsInfo>,
    #[prost(uint32, repeated, tag = "9", packed = "false")]
    pub clean_chapter: Vec<u32>,
    #[prost(message, repeated, tag = "10")]
    pub chapter_award: Vec<Chapterawardinfo>,
    #[prost(message, repeated, tag = "11")]
    pub fleet_list: Vec<Fleetinfo>,
    #[prost(uint32, repeated, tag = "12", packed = "false")]
    pub new_flag_port_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "13", packed = "false")]
    pub global_flag_list: Vec<u32>,
}

impl crate::packet::Required for Sc33001 {
    const REQUIRED: &'static [u32] = &[2, 4, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33102 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub world: Option<Worldinfo>,
    #[prost(message, repeated, tag = "3")]
    pub chapter_award: Vec<Chapterawardinfo>,
    #[prost(message, required, tag = "4")]
    pub count_info: Countinfo,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub port_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "6", packed = "false")]
    pub new_flag_port_list: Vec<u32>,
}

impl crate::packet::Required for Sc33102 {
    const REQUIRED: &'static [u32] = &[1, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33104 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub move_path: Vec<Chaptercellpos>,
    #[prost(message, repeated, tag = "3")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(uint32, optional, tag = "4")]
    pub enter_map_id: Option<u32>,
    #[prost(message, repeated, tag = "5")]
    pub ship_update: Vec<Shipinchapter>,
    #[prost(message, repeated, tag = "6")]
    pub ai_act_list: Vec<AiAct>,
    #[prost(message, optional, tag = "7")]
    pub id: Option<Worldmapid>,
    #[prost(message, repeated, tag = "8")]
    pub land_list: Vec<Landinfo>,
    #[prost(message, repeated, tag = "9")]
    pub group_update: Vec<Groupinfoupdate>,
    #[prost(uint32, required, tag = "10")]
    pub event_id: u32,
    #[prost(message, repeated, tag = "11")]
    pub pos_list: Vec<Worldposinfo>,
    #[prost(uint32, optional, tag = "12")]
    pub action_power: Option<u32>,
    #[prost(uint32, optional, tag = "13")]
    pub action_power_extra: Option<u32>,
    #[prost(message, repeated, tag = "14")]
    pub target_list: Vec<Worldtarget>,
    #[prost(message, repeated, tag = "15")]
    pub cmd_collection_list: Vec<Groupcmdcollection>,
}

impl crate::packet::Required for Sc33104 {
    const REQUIRED: &'static [u32] = &[1, 10];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33107 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub map: Option<Mapinfo>,
    #[prost(uint32, optional, tag = "3")]
    pub is_reset: Option<u32>,
}

impl crate::packet::Required for Sc33107 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33109 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc33109 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33111 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc33111 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33113 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "3")]
    pub time: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub sairen_chapter: Vec<u32>,
}

impl crate::packet::Required for Sc33113 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33114 {
    #[prost(uint32, required, tag = "1")]
    pub is_world_open: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub cmd_id_list: Vec<u32>,
    #[prost(uint32, required, tag = "4")]
    pub progress: u32,
}

impl crate::packet::Required for Sc33114 {
    const REQUIRED: &'static [u32] = &[1, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33203 {
    #[prost(message, repeated, tag = "1")]
    pub update_list: Vec<TaskInfo>,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33206 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub task: Option<TaskInfo>,
}

impl crate::packet::Required for Sc33206 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33208 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "3")]
    pub exp: u32,
    #[prost(uint32, required, tag = "4")]
    pub intimacy: u32,
}

impl crate::packet::Required for Sc33208 {
    const REQUIRED: &'static [u32] = &[1, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33302 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc33302 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33402 {
    #[prost(message, optional, tag = "1")]
    pub port: Option<PortInfo>,
}

impl crate::packet::Required for Sc33402 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33404 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc33404 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33408 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc33408 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33410 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "3")]
    pub group_list: Vec<Groupinchapter>,
}

impl crate::packet::Required for Sc33410 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33414 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub task_list: Vec<u32>,
    #[prost(uint32, required, tag = "3")]
    pub next_refresh_time: u32,
}

impl crate::packet::Required for Sc33414 {
    const REQUIRED: &'static [u32] = &[1, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33416 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub task_list: Vec<TaskInfo>,
}

impl crate::packet::Required for Sc33416 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33510 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc33510 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33603 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc33603 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34002 {
    #[prost(message, repeated, tag = "1")]
    pub meta_ship_list: Vec<MetaShipInfo>,
}

impl crate::packet::Required for Sc34002 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc34004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34502 {
    #[prost(uint32, required, tag = "1")]
    pub fight_count: u32,
    #[prost(uint32, required, tag = "2")]
    pub fight_count_update_time: u32,
    #[prost(message, optional, tag = "3")]
    pub self_boss: Option<WorldbossInfo>,
    #[prost(message, repeated, tag = "4")]
    pub other_boss: Vec<WorldbossInfo>,
    #[prost(uint32, required, tag = "5")]
    pub summon_pt: u32,
    #[prost(uint32, required, tag = "6")]
    pub summon_pt_old: u32,
    #[prost(uint32, required, tag = "7")]
    pub summon_pt_daily_acc: u32,
    #[prost(uint32, required, tag = "8")]
    pub summon_pt_old_daily_acc: u32,
    #[prost(uint32, required, tag = "9")]
    pub summon_free: u32,
    #[prost(uint32, required, tag = "10")]
    pub auto_fight_finish_time: u32,
    #[prost(uint32, required, tag = "11")]
    pub default_boss_id: u32,
    #[prost(uint32, required, tag = "12")]
    pub auto_fight_max_damage: u32,
    #[prost(uint32, required, tag = "13")]
    pub guild_support: u32,
    #[prost(uint32, required, tag = "14")]
    pub friend_support: u32,
    #[prost(uint32, required, tag = "15")]
    pub world_support: u32,
    #[prost(uint32, required, tag = "16")]
    pub self_boss_lv: u32,
}

impl crate::packet::Required for Sc34502 {
    const REQUIRED: &'static [u32] = &[1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34504 {
    #[prost(message, repeated, tag = "1")]
    pub boss_list: Vec<WorldbossInfo>,
}

impl crate::packet::Required for Sc34504 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34506 {
    #[prost(message, repeated, tag = "1")]
    pub rank_list: Vec<WorldbossRank>,
}

impl crate::packet::Required for Sc34506 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34508 {
    #[prost(uint32, required, tag = "1")]
    pub boss_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub hp: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34510 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc34510 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34512 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc34512 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34514 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc34514 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34516 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc34516 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34518 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<WorldbossSimple>,
}

impl crate::packet::Required for Sc34518 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34520 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub ship_list: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc34520 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34522 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub boss: Option<WorldbossInfo>,
}

impl crate::packet::Required for Sc34522 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34524 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub auto_fight_finish_time: u32,
}

impl crate::packet::Required for Sc34524 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34526 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
    #[prost(uint32, required, tag = "3")]
    pub damage: u32,
    #[prost(uint32, required, tag = "4")]
    pub oil: u32,
}

impl crate::packet::Required for Sc34526 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc34528 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc34528 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc40002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, optional, tag = "2")]
    pub key: Option<u32>,
    #[prost(message, repeated, tag = "3")]
    pub drop_performance: Vec<Dropperformance>,
}

impl crate::packet::Required for Sc40002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc40004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_info: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "3")]
    pub extra_drop_info: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "4")]
    pub player_exp: u32,
    #[prost(message, repeated, tag = "5")]
    pub ship_exp_list: Vec<ShipExp>,
    #[prost(uint32, required, tag = "6")]
    pub mvp: u32,
    #[prost(message, repeated, tag = "7")]
    pub commander_exp: Vec<CommanderExp>,
    #[prost(message, repeated, tag = "8")]
    pub hp_drop_info: Vec<Hpdropinfo>,
}

impl crate::packet::Required for Sc40004 {
    const REQUIRED: &'static [u32] = &[1, 4, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc40006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc40006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc40008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub reward_list: Vec<QuickReward>,
}

impl crate::packet::Required for Sc40008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50000 {
    #[prost(message, repeated, tag = "1")]
    pub friend_list: Vec<FriendInfo>,
    #[prost(message, repeated, tag = "2")]
    pub request_list: Vec<MsgInfo>,
}

impl crate::packet::Required for Sc50000 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub player: Option<DetailInfo>,
}

impl crate::packet::Required for Sc50002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50007 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50007 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50015 {
    #[prost(message, repeated, tag = "1")]
    pub player_list: Vec<PlayerInfo>,
}

impl crate::packet::Required for Sc50015 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50017 {
    #[prost(message, repeated, tag = "1")]
    pub black_list: Vec<PlayerInfo>,
}

impl crate::packet::Required for Sc50017 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50019 {
    #[prost(message, repeated, tag = "1")]
    pub user_list: Vec<FriendInfo>,
}

impl crate::packet::Required for Sc50019 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50101 {
    #[prost(message, required, tag = "1")]
    pub player: PlayerInfo,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(string, required, tag = "3")]
    pub content: String,
}

impl crate::packet::Required for Sc50101 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50013 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50104 {
    #[prost(message, required, tag = "1")]
    pub msg: MsgInfo,
}

impl crate::packet::Required for Sc50104 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50106 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50106 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50108 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50108 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50110 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50110 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50116 {
    #[prost(message, required, tag = "1")]
    pub player: PlayerInfo,
    #[prost(uint32, required, tag = "2")]
    pub r#type: u32,
    #[prost(string, required, tag = "3")]
    pub content: String,
}

impl crate::packet::Required for Sc50116 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50112 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc50112 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc50114 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub player: PlayerInfo,
}

impl crate::packet::Required for Sc50114 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60000 {
    #[prost(message, required, tag = "1")]
    pub guild: GuildInfo,
}

impl crate::packet::Required for Sc60000 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
}

impl crate::packet::Required for Sc60002 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60004 {
    #[prost(message, repeated, tag = "2")]
    pub request_list: Vec<MsgInfo>,
}

impl crate::packet::Required for Sc60004 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60008 {
    #[prost(message, required, tag = "1")]
    pub chat: GuideChat,
}

impl crate::packet::Required for Sc60008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60011 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60011 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60013 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60013 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60015 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60015 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60017 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60017 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60019 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60019 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60023 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60025 {
    #[prost(message, repeated, tag = "1")]
    pub guild_list: Vec<GuildSimpleInfo>,
}

impl crate::packet::Required for Sc60025 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60027 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc60027 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60029 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub guild: Vec<GuildSimpleInfo>,
}

impl crate::packet::Required for Sc60029 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60030 {
    #[prost(message, required, tag = "1")]
    pub guild: GuildBaseInfo,
}

impl crate::packet::Required for Sc60030 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60031 {
    #[prost(message, repeated, tag = "1")]
    pub member_list: Vec<MemberInfo>,
    #[prost(message, repeated, tag = "2")]
    pub log_list: Vec<LogInfo>,
}

impl crate::packet::Required for Sc60031 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60034 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub info: ShopInfo,
}

impl crate::packet::Required for Sc60034 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60036 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc60036 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60101 {
    #[prost(message, repeated, tag = "1")]
    pub chat_list: Vec<GuideChat>,
}

impl crate::packet::Required for Sc60101 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc60103 {
    #[prost(message, required, tag = "1")]
    pub user_info: UserGuildInfo,
}

impl crate::packet::Required for Sc60103 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub operation: Option<CurrentOperation>,
}

impl crate::packet::Required for Sc61006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub person_ships: Vec<ShipidPosInfo>,
}

impl crate::packet::Required for Sc61010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub ships: Vec<TeamChunk>,
    #[prost(message, repeated, tag = "3")]
    pub recommends: Vec<TeamCell>,
}

impl crate::packet::Required for Sc61012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61016 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61018 {
    #[prost(message, repeated, tag = "1")]
    pub reports: Vec<Report>,
}

impl crate::packet::Required for Sc61018 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61020 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc61020 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61024 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub event_info: Option<EventBase>,
    #[prost(message, optional, tag = "3")]
    pub completed_info: Option<EventBaseCompleted>,
}

impl crate::packet::Required for Sc61024 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61026 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61026 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61028 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, required, tag = "2")]
    pub boss_event: EventBoss,
}

impl crate::packet::Required for Sc61028 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61030 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<RankInfoP61>,
}

impl crate::packet::Required for Sc61030 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61032 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61032 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61034 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc61034 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61036 {
    #[prost(message, repeated, tag = "1")]
    pub recommends: Vec<TeamCell>,
}

impl crate::packet::Required for Sc61036 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc61038 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<RankInfoP61>,
}

impl crate::packet::Required for Sc61038 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62003 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub donate_tasks: Vec<u32>,
}

impl crate::packet::Required for Sc62003 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62005 {
    #[prost(uint32, required, tag = "1")]
    pub benefit_finish_time: u32,
}

impl crate::packet::Required for Sc62005 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc62008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc62010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub inclog: Vec<CapitalLog>,
    #[prost(message, repeated, tag = "3")]
    pub declog: Vec<CapitalLog>,
    #[prost(message, repeated, tag = "4")]
    pub otherlog: Vec<CapitalLog>,
}

impl crate::packet::Required for Sc62012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc62014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62016 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc62016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62018 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Sc62018 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62021 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc62021 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62023 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
}

impl crate::packet::Required for Sc62023 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62025 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub capital: u32,
}

impl crate::packet::Required for Sc62025 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62030 {
    #[prost(message, repeated, tag = "1")]
    pub list: Vec<RankInfo>,
}

impl crate::packet::Required for Sc62030 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc62101 {
    #[prost(message, repeated, tag = "1")]
    pub technologys: Vec<GuildTechnology>,
}

impl crate::packet::Required for Sc62101 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63000 {
    #[prost(message, repeated, tag = "1")]
    pub refresh_list: Vec<Technologyrefresh>,
    #[prost(uint32, required, tag = "2")]
    pub refresh_flag: u32,
    #[prost(message, required, tag = "3")]
    pub catchup: Technologycatchup,
    #[prost(message, repeated, tag = "4")]
    pub queue: Vec<Technologyinfo>,
}

impl crate::packet::Required for Sc63000 {
    const REQUIRED: &'static [u32] = &[2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
}

impl crate::packet::Required for Sc63002 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub common_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "3")]
    pub refresh_list: Vec<Technologyrefresh>,
    #[prost(message, repeated, tag = "4")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "5")]
    pub catchup_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "6")]
    pub catchupact_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc63004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub refresh_list: Vec<Technologyrefresh>,
}

impl crate::packet::Required for Sc63008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63012 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63012 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63014 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub refresh_list: Vec<Technologyrefresh>,
}

impl crate::packet::Required for Sc63014 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63016 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drops: Vec<Technologydrop>,
}

impl crate::packet::Required for Sc63016 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63100 {
    #[prost(message, repeated, tag = "1")]
    pub blueprint_list: Vec<Bluprintinfo>,
    #[prost(uint32, required, tag = "2")]
    pub cold_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub daily_catchup_strengthen: u32,
    #[prost(uint32, required, tag = "4")]
    pub daily_catchup_strengthen_ur: u32,
}

impl crate::packet::Required for Sc63100 {
    const REQUIRED: &'static [u32] = &[2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63201 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
}

impl crate::packet::Required for Sc63201 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63203 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub ship: Option<Shipinfo>,
}

impl crate::packet::Required for Sc63203 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63205 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63205 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63207 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63207 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63209 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63209 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63211 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63211 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63213 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63213 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63215 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub ship: Option<Shipinfo>,
}

impl crate::packet::Required for Sc63215 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63302 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63302 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63304 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63304 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63306 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub ship: Option<Shipinfo>,
}

impl crate::packet::Required for Sc63306 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63308 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub switch_cnt: u32,
}

impl crate::packet::Required for Sc63308 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63310 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(uint32, required, tag = "2")]
    pub switch_cnt: u32,
}

impl crate::packet::Required for Sc63310 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63312 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc63312 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63314 {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub double_exp: u32,
    #[prost(uint32, required, tag = "3")]
    pub exp: u32,
    #[prost(uint32, required, tag = "4")]
    pub skill_id: u32,
    #[prost(message, repeated, tag = "5")]
    pub tasks: Vec<FinishTask>,
    #[prost(uint32, required, tag = "6")]
    pub switch_cnt: u32,
    #[prost(message, repeated, tag = "7")]
    pub skill_exp: Vec<SkillExp>,
}

impl crate::packet::Required for Sc63314 {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63315 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub arg1: Vec<u32>,
}

impl crate::packet::Required for Sc63315 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63318 {
    #[prost(message, repeated, tag = "1")]
    pub info_list: Vec<MetaSkillSimpleInfo>,
}

impl crate::packet::Required for Sc63318 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63320 {
    #[prost(uint32, required, tag = "1")]
    pub ret: u32,
    #[prost(uint32, optional, tag = "2")]
    pub level: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub exp: Option<u32>,
}

impl crate::packet::Required for Sc63320 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc64000 {
    #[prost(message, repeated, tag = "1")]
    pub tech_list: Vec<Fleettech>,
    #[prost(message, repeated, tag = "2")]
    pub techset_list: Vec<Techset>,
}

impl crate::packet::Required for Sc64000 {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc64002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc64002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc64004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc64004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc64006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub rewards: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc64006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc64008 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub rewards: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc64008 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc64010 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc64010 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc64991 {
    #[prost(message, required, tag = "1")]
    pub test: TempTest,
    #[prost(message, optional, tag = "2")]
    pub test2: Option<TempTest>,
}

impl crate::packet::Required for Sc64991 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc70002 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc70002 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc70004 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc70004 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc70006 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, optional, tag = "2")]
    pub ship: Option<Shipinfo>,
}

impl crate::packet::Required for Sc70006 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SelectInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub num: u32,
}

impl crate::packet::Required for SelectInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Serverinfo {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ids: Vec<u32>,
    #[prost(string, required, tag = "2")]
    pub ip: String,
    #[prost(uint32, required, tag = "3")]
    pub port: u32,
    #[prost(uint32, required, tag = "4")]
    pub state: u32,
    #[prost(string, required, tag = "5")]
    pub name: String,
    #[prost(uint32, optional, tag = "6")]
    pub tag_state: Option<u32>,
    #[prost(uint32, optional, tag = "7")]
    pub sort: Option<u32>,
    #[prost(string, optional, tag = "8")]
    pub proxy_ip: Option<String>,
    #[prost(uint32, optional, tag = "9")]
    pub proxy_port: Option<u32>,
}

impl crate::packet::Required for Serverinfo {
    const REQUIRED: &'static [u32] = &[2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipidPos {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
}

impl crate::packet::Required for ShipidPos {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipidPosInfo {
    #[prost(uint32, required, tag = "1")]
    pub pos: u32,
    #[prost(message, required, tag = "2")]
    pub ship: Shipinfo,
    #[prost(uint32, required, tag = "3")]
    pub last_time: u32,
}

impl crate::packet::Required for ShipidPosInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Shipinchallenge {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub hp_rant: u32,
    #[prost(message, required, tag = "3")]
    pub ship_info: Shipinfo,
}

impl crate::packet::Required for Shipinchallenge {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Shipinchapter {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub hp_rant: u32,
    #[prost(message, repeated, tag = "3")]
    pub buff_list: Vec<BuffInfo>,
}

impl crate::packet::Required for Shipinchapter {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Shipinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub template_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub level: u32,
    #[prost(uint32, required, tag = "4")]
    pub exp: u32,
    #[prost(message, repeated, tag = "5")]
    pub equip_info_list: Vec<EquipskinInfo>,
    #[prost(uint32, required, tag = "6")]
    pub energy: u32,
    #[prost(uint32, required, tag = "7")]
    pub state: u32,
    #[prost(uint32, required, tag = "8")]
    pub is_locked: u32,
    #[prost(message, repeated, tag = "9")]
    pub transform_list: Vec<TransformInfo>,
    #[prost(message, repeated, tag = "10")]
    pub skill_id_list: Vec<Shipskill>,
    #[prost(uint32, required, tag = "11")]
    pub intimacy: u32,
    #[prost(uint32, required, tag = "12")]
    pub proficiency: u32,
    #[prost(message, repeated, tag = "13")]
    pub strength_list: Vec<StrengthInfo>,
    #[prost(uint32, required, tag = "14")]
    pub create_time: u32,
    #[prost(uint32, required, tag = "15")]
    pub skin_id: u32,
    #[prost(uint32, required, tag = "16")]
    pub propose: u32,
    #[prost(string, optional, tag = "17")]
    pub name: Option<String>,
    #[prost(uint32, optional, tag = "18")]
    pub change_name_timestamp: Option<u32>,
    #[prost(uint32, required, tag = "19")]
    pub max_level: u32,
    #[prost(uint32, optional, tag = "20")]
    pub common_flag: Option<u32>,
    #[prost(uint32, required, tag = "21")]
    pub activity_npc: u32,
    #[prost(uint32, repeated, tag = "22", packed = "false")]
    pub meta_repair_list: Vec<u32>,
    #[prost(message, optional, tag = "23")]
    pub spweapon: Option<Spweaponinfo>,
    #[prost(message, repeated, tag = "24")]
    pub skin_shadow_list: Vec<Kvdata>,
    #[prost(uint32, repeated, tag = "25", packed = "false")]
    pub char_random_flag: Vec<u32>,
}

impl crate::packet::Required for Shipinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6, 7, 8, 11, 12, 14, 15, 16, 19, 21];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipinfoInDorm {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub floor: u32,
    #[prost(uint32, required, tag = "3")]
    pub pop_icon: u32,
    #[prost(uint32, required, tag = "4")]
    pub pop_intimacy: u32,
    #[prost(uint32, required, tag = "5")]
    pub tid: u32,
    #[prost(uint32, required, tag = "6")]
    pub skin_id: u32,
}

impl crate::packet::Required for ShipinfoInDorm {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Shipskill {
    #[prost(uint32, required, tag = "1")]
    pub skill_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skill_lv: u32,
    #[prost(uint32, required, tag = "3")]
    pub skill_exp: u32,
}

impl crate::packet::Required for Shipskill {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipDiscussInfo {
    #[prost(uint32, required, tag = "1")]
    pub ship_group_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub discuss_count: u32,
    #[prost(uint32, required, tag = "3")]
    pub heart_count: u32,
    #[prost(message, repeated, tag = "4")]
    pub discuss_list: Vec<DiscussInfo>,
    #[prost(uint32, required, tag = "5")]
    pub daily_discuss_count: u32,
}

impl crate::packet::Required for ShipDiscussInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipExp {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
    #[prost(uint32, required, tag = "3")]
    pub intimacy: u32,
    #[prost(uint32, required, tag = "4")]
    pub energy: u32,
}

impl crate::packet::Required for ShipExp {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipInEvent {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub template_id: u32,
    #[prost(uint32, required, tag = "4")]
    pub skin: u32,
}

impl crate::packet::Required for ShipInEvent {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipStatisticsAward {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub award_index: Vec<u32>,
}

impl crate::packet::Required for ShipStatisticsAward {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipStatisticsInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub star: u32,
    #[prost(uint32, required, tag = "3")]
    pub heart_flag: u32,
    #[prost(uint32, required, tag = "4")]
    pub heart_count: u32,
    #[prost(uint32, required, tag = "5")]
    pub marry_flag: u32,
    #[prost(uint32, required, tag = "6")]
    pub intimacy_max: u32,
    #[prost(uint32, required, tag = "7")]
    pub lv_max: u32,
}

impl crate::packet::Required for ShipStatisticsInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShipTakingData {
    #[prost(uint32, required, tag = "1")]
    pub uid: u32,
    #[prost(uint32, required, tag = "2")]
    pub isnew: u32,
}

impl crate::packet::Required for ShipTakingData {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Shopinfo {
    #[prost(uint32, required, tag = "1")]
    pub shop_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pay_count: u32,
}

impl crate::packet::Required for Shopinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Shoppingstreet {
    #[prost(uint32, required, tag = "1")]
    pub lv: u32,
    #[prost(uint32, required, tag = "2")]
    pub next_flash_time: u32,
    #[prost(uint32, required, tag = "3")]
    pub lv_up_time: u32,
    #[prost(message, repeated, tag = "4")]
    pub goods_list: Vec<Streetgoods>,
    #[prost(uint32, required, tag = "5")]
    pub flash_count: u32,
}

impl crate::packet::Required for Shoppingstreet {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ShopInfo {
    #[prost(uint32, required, tag = "1")]
    pub refresh_count: u32,
    #[prost(uint32, required, tag = "2")]
    pub next_refresh_time: u32,
    #[prost(message, repeated, tag = "3")]
    pub good_list: Vec<GoodsInfo>,
}

impl crate::packet::Required for ShopInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Skillinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
}

impl crate::packet::Required for Skillinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SkillClass {
    #[prost(uint32, required, tag = "1")]
    pub room_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub finish_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub skill_pos: u32,
    #[prost(uint32, required, tag = "6")]
    pub exp: u32,
}

impl crate::packet::Required for SkillClass {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SkillExp {
    #[prost(uint32, required, tag = "1")]
    pub skill_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
}

impl crate::packet::Required for SkillExp {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SkinForbidden {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub sort_order: u32,
    #[prost(uint32, required, tag = "3")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "4")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub stop_time: u32,
}

impl crate::packet::Required for SkinForbidden {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SkinHiddenInfo {
    #[prost(uint32, required, tag = "1")]
    pub skin_id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub hidden_parts: Vec<u32>,
}

impl crate::packet::Required for SkinHiddenInfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Spweaponinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub template_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub attr_1: u32,
    #[prost(uint32, required, tag = "4")]
    pub attr_2: u32,
    #[prost(uint32, required, tag = "5")]
    pub attr_temp_1: u32,
    #[prost(uint32, required, tag = "6")]
    pub attr_temp_2: u32,
    #[prost(uint32, required, tag = "7")]
    pub effect: u32,
    #[prost(uint32, required, tag = "8")]
    pub pt: u32,
}

impl crate::packet::Required for Spweaponinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 8];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Statisticsinfo {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub damage_cause: u32,
    #[prost(uint32, required, tag = "3")]
    pub damage_caused: u32,
    #[prost(uint32, required, tag = "4")]
    pub hp_rest: u32,
    #[prost(uint32, required, tag = "5")]
    pub max_damage_once: u32,
    #[prost(uint32, required, tag = "6")]
    pub ship_gear_score: u32,
}

impl crate::packet::Required for Statisticsinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Strategyinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for Strategyinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Streetgoods {
    #[prost(uint32, required, tag = "1")]
    pub goods_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub discount: u32,
    #[prost(uint32, required, tag = "3")]
    pub buy_count: u32,
}

impl crate::packet::Required for Streetgoods {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct StrengthInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub exp: u32,
}

impl crate::packet::Required for StrengthInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Targetinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
    #[prost(string, required, tag = "3")]
    pub name: String,
    #[prost(uint32, required, tag = "4")]
    pub score: u32,
    #[prost(uint32, required, tag = "5")]
    pub rank: u32,
    #[prost(message, repeated, tag = "6")]
    pub vanguard_ship_list: Vec<Shipinfo>,
    #[prost(message, repeated, tag = "7")]
    pub main_ship_list: Vec<Shipinfo>,
    #[prost(message, optional, tag = "8")]
    pub display: Option<Displayinfo>,
}

impl crate::packet::Required for Targetinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Taskinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
    #[prost(uint32, required, tag = "3")]
    pub accept_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub submit_time: u32,
}

impl crate::packet::Required for Taskinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TaskAdd {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
    #[prost(uint32, required, tag = "3")]
    pub accept_time: u32,
    #[prost(uint32, optional, tag = "4")]
    pub submit_time: Option<u32>,
}

impl crate::packet::Required for TaskAdd {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TaskInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
    #[prost(uint32, required, tag = "3")]
    pub accept_time: u32,
    #[prost(uint32, required, tag = "4")]
    pub submite_time: u32,
    #[prost(uint32, required, tag = "5")]
    pub event_map_id: u32,
}

impl crate::packet::Required for TaskInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TaskProgress {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
}

impl crate::packet::Required for TaskProgress {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TaskUpdate {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub mode: u32,
    #[prost(uint32, required, tag = "3")]
    pub progress: u32,
}

impl crate::packet::Required for TaskUpdate {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbbenefit {
    #[prost(message, repeated, tag = "1")]
    pub actives: Vec<Tbbf>,
}

impl crate::packet::Required for Tbbenefit {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbbenefitval {
    #[prost(uint32, required, tag = "1")]
    pub buffid: u32,
    #[prost(message, repeated, tag = "2")]
    pub benefitval: Vec<Kvdata>,
}

impl crate::packet::Required for Tbbenefitval {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbbf {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub round: u32,
    #[prost(uint32, required, tag = "3")]
    pub is_pending: u32,
}

impl crate::packet::Required for Tbbf {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbbfchange {
    #[prost(uint32, required, tag = "1")]
    pub drop_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub drop_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub positive_counter: u32,
    #[prost(uint32, required, tag = "4")]
    pub negative_counter: u32,
}

impl crate::packet::Required for Tbbfchange {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbbfcounter {
    #[prost(uint32, required, tag = "1")]
    pub group: u32,
    #[prost(message, repeated, tag = "2")]
    pub change: Vec<Tbbfchange>,
}

impl crate::packet::Required for Tbbfcounter {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbdisplay {
    #[prost(message, repeated, tag = "1")]
    pub benefit_display: Vec<Tbdrop>,
    #[prost(message, repeated, tag = "2")]
    pub dollar_num_display: Vec<Tbbenefitval>,
    #[prost(message, repeated, tag = "3")]
    pub counter: Vec<Tbbfcounter>,
}

impl crate::packet::Required for Tbdisplay {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbdrop {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
    #[prost(uint32, required, tag = "2")]
    pub id: u32,
    #[prost(int32, required, tag = "3")]
    pub number: i32,
}

impl crate::packet::Required for Tbdrop {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbdrops {
    #[prost(message, repeated, tag = "1")]
    pub base_drop: Vec<Tbdrop>,
    #[prost(message, repeated, tag = "2")]
    pub benefit_drop: Vec<Tbdrop>,
    #[prost(message, required, tag = "3")]
    pub display: Tbdisplay,
}

impl crate::packet::Required for Tbdrops {
    const REQUIRED: &'static [u32] = &[3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsm {
    #[prost(uint32, required, tag = "1")]
    pub system_no: u32,
    #[prost(uint32, required, tag = "2")]
    pub current_node: u32,
    #[prost(message, repeated, tag = "3")]
    pub cache: Vec<Tbfsmcache>,
    #[prost(message, repeated, tag = "4")]
    pub priority_fsm: Vec<Tbfsm>,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub tarot_selects: Vec<u32>,
}

impl crate::packet::Required for Tbfsm {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcache {
    #[prost(message, repeated, tag = "1")]
    pub cache_plan: Vec<Tbfsmcacheplan>,
    #[prost(message, repeated, tag = "2")]
    pub cache_talent: Vec<Tbfsmcachetalent>,
    #[prost(message, repeated, tag = "3")]
    pub cache_site: Vec<Tbfsmcachesite>,
    #[prost(message, repeated, tag = "4")]
    pub cache_chat: Vec<Tbfsmcachechat>,
    #[prost(message, repeated, tag = "5")]
    pub cache_end: Vec<Tbfsmcacheend>,
    #[prost(message, repeated, tag = "6")]
    pub cache_mind: Vec<Tbfsmcachemind>,
    #[prost(message, repeated, tag = "7")]
    pub cache_nin1: Vec<Tbfsmcachenin1>,
    #[prost(message, repeated, tag = "8")]
    pub cache_affix_up: Vec<Tbfsmcacheaffixup>,
    #[prost(message, repeated, tag = "9")]
    pub cache_tarot: Vec<Tbfsmcachetarot>,
    #[prost(message, repeated, tag = "10")]
    pub cache_eval: Vec<Tbfsmcacheeval>,
}

impl crate::packet::Required for Tbfsmcache {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcacheaffixup {}

impl crate::packet::Required for Tbfsmcacheaffixup {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcachechat {
    #[prost(uint32, required, tag = "1")]
    pub finished: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub chats: Vec<u32>,
}

impl crate::packet::Required for Tbfsmcachechat {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcacheend {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ends: Vec<u32>,
    #[prost(uint32, required, tag = "2")]
    pub select: u32,
}

impl crate::packet::Required for Tbfsmcacheend {
    const REQUIRED: &'static [u32] = &[2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcacheeval {
    #[prost(uint32, required, tag = "1")]
    pub is_finished: u32,
}

impl crate::packet::Required for Tbfsmcacheeval {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcachemind {}

impl crate::packet::Required for Tbfsmcachemind {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcachenin1 {
    #[prost(message, repeated, tag = "1")]
    pub selects: Vec<Tbdrop>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub reroll_count: Vec<u32>,
    #[prost(uint32, required, tag = "3")]
    pub is_from_shop: u32,
}

impl crate::packet::Required for Tbfsmcachenin1 {
    const REQUIRED: &'static [u32] = &[3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcacheplan {
    #[prost(uint32, required, tag = "1")]
    pub cur_index: u32,
    #[prost(message, repeated, tag = "2")]
    pub plans: Vec<Kvdata>,
}

impl crate::packet::Required for Tbfsmcacheplan {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcachesite {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub events: Vec<u32>,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub shops: Vec<u32>,
    #[prost(message, repeated, tag = "3")]
    pub buys: Vec<Kvdata>,
    #[prost(message, required, tag = "4")]
    pub state: Kvdata,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub character_this_round: Vec<u32>,
    #[prost(uint32, required, tag = "6")]
    pub refresh_count: u32,
}

impl crate::packet::Required for Tbfsmcachesite {
    const REQUIRED: &'static [u32] = &[4, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcachetalent {
    #[prost(uint32, required, tag = "1")]
    pub finished: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub talents: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub retalents: Vec<u32>,
}

impl crate::packet::Required for Tbfsmcachetalent {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbfsmcachetarot {}

impl crate::packet::Required for Tbfsmcachetarot {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, required, tag = "2")]
    pub fsm: Tbfsm,
    #[prost(message, required, tag = "3")]
    pub round: Tbround,
    #[prost(message, required, tag = "4")]
    pub res: Tbres,
    #[prost(message, required, tag = "5")]
    pub talent: Tbtalent,
    #[prost(message, required, tag = "6")]
    pub plan: Tbplan,
    #[prost(message, required, tag = "7")]
    pub site: Tbsite,
    #[prost(message, repeated, tag = "8")]
    pub evaluations: Vec<Kvdata>,
    #[prost(string, required, tag = "9")]
    pub name: String,
    #[prost(uint32, required, tag = "10")]
    pub favor_lv: u32,
    #[prost(message, required, tag = "11")]
    pub benefit: Tbbenefit,
    #[prost(uint32, required, tag = "12")]
    pub difficulty: u32,
    #[prost(uint32, required, tag = "13")]
    pub eval_fail: u32,
    #[prost(message, required, tag = "14")]
    pub display: Tbdisplay,
}

impl crate::packet::Required for Tbinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbpermanent {
    #[prost(uint32, required, tag = "1")]
    pub ng_plus_count: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub polaroids: Vec<u32>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub endings: Vec<u32>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub active_endings: Vec<u32>,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub tarot_archive: Vec<u32>,
    #[prost(uint32, required, tag = "6")]
    pub max_round: u32,
}

impl crate::packet::Required for Tbpermanent {
    const REQUIRED: &'static [u32] = &[1, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbplan {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub plan_upgrade: Vec<u32>,
}

impl crate::packet::Required for Tbplan {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbres {
    #[prost(message, repeated, tag = "1")]
    pub attrs: Vec<Kvdata>,
    #[prost(message, repeated, tag = "2")]
    pub resource: Vec<Kvdata>,
}

impl crate::packet::Required for Tbres {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbround {
    #[prost(uint32, required, tag = "1")]
    pub round: u32,
    #[prost(uint32, required, tag = "2")]
    pub in_temp: u32,
    #[prost(uint32, required, tag = "3")]
    pub temp_round: u32,
}

impl crate::packet::Required for Tbround {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbsite {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub characters: Vec<u32>,
    #[prost(message, repeated, tag = "2")]
    pub work_counter: Vec<Kvdata>,
    #[prost(uint32, repeated, tag = "3", packed = "false")]
    pub works: Vec<u32>,
    #[prost(message, repeated, tag = "4")]
    pub event_counter: Vec<Kvdata>,
}

impl crate::packet::Required for Tbsite {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tbtalent {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub talents: Vec<u32>,
}

impl crate::packet::Required for Tbtalent {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TeamCell {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub ship_id: u32,
}

impl crate::packet::Required for TeamCell {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TeamChunk {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(message, repeated, tag = "2")]
    pub ships: Vec<Shipinfo>,
}

impl crate::packet::Required for TeamChunk {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TeamInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub ship_list: Vec<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub commander_main: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub commander_sub: Option<u32>,
}

impl crate::packet::Required for TeamInfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Technologycatchup {
    #[prost(uint32, required, tag = "1")]
    pub version: u32,
    #[prost(uint32, required, tag = "2")]
    pub target: u32,
    #[prost(message, repeated, tag = "3")]
    pub pursuings: Vec<Techpursuing>,
}

impl crate::packet::Required for Technologycatchup {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Technologydrop {
    #[prost(message, repeated, tag = "1")]
    pub common_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "3")]
    pub catchup_list: Vec<Dropinfo>,
    #[prost(message, repeated, tag = "4")]
    pub catchupact_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Technologydrop {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Technologyinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub time: u32,
}

impl crate::packet::Required for Technologyinfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Technologyrefresh {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub target: u32,
    #[prost(message, repeated, tag = "3")]
    pub technologys: Vec<Technologyinfo>,
}

impl crate::packet::Required for Technologyrefresh {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Techpursuing {
    #[prost(uint32, required, tag = "1")]
    pub version: u32,
    #[prost(uint32, required, tag = "2")]
    pub number: u32,
    #[prost(message, repeated, tag = "3")]
    pub dr_numbers: Vec<DrNumber>,
}

impl crate::packet::Required for Techpursuing {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Techset {
    #[prost(uint32, required, tag = "1")]
    pub ship_type: u32,
    #[prost(uint32, required, tag = "2")]
    pub attr_type: u32,
    #[prost(uint32, required, tag = "3")]
    pub set_value: u32,
}

impl crate::packet::Required for Techset {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TempTest {
    #[prost(message, optional, tag = "1")]
    pub message_test: Option<Testtt>,
    #[prost(uint32, optional, tag = "2")]
    pub int_test: Option<u32>,
}

impl crate::packet::Required for TempTest {
    const REQUIRED: &'static [u32] = &[];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Testtt {
    #[prost(uint32, required, tag = "1")]
    pub test: u32,
}

impl crate::packet::Required for Testtt {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct ThemeMd5 {
    #[prost(string, required, tag = "1")]
    pub id: String,
    #[prost(string, required, tag = "2")]
    pub md5: String,
}

impl crate::packet::Required for ThemeMd5 {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TimeRewardInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub timestamp: u32,
    #[prost(string, required, tag = "3")]
    pub title: String,
    #[prost(string, required, tag = "4")]
    pub text: String,
    #[prost(message, repeated, tag = "5")]
    pub attachment_list: Vec<Dropinfo>,
    #[prost(uint32, required, tag = "6")]
    pub attach_flag: u32,
    #[prost(uint32, required, tag = "7")]
    pub send_time: u32,
}

impl crate::packet::Required for TimeRewardInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct TransformInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
}

impl crate::packet::Required for TransformInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Tuthandbook {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub pt: u32,
    #[prost(uint32, required, tag = "3")]
    pub award: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub finished_task_ids: Vec<u32>,
}

impl crate::packet::Required for Tuthandbook {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Userchallengeinfo {
    #[prost(uint32, required, tag = "1")]
    pub current_score: u32,
    #[prost(uint32, required, tag = "2")]
    pub level: u32,
    #[prost(message, repeated, tag = "3")]
    pub groupinc_list: Vec<Groupinfoinchallenge>,
    #[prost(uint32, required, tag = "4")]
    pub mode: u32,
    #[prost(uint32, required, tag = "5")]
    pub issl: u32,
    #[prost(uint32, required, tag = "6")]
    pub season_id: u32,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub dungeon_id_list: Vec<u32>,
    #[prost(uint32, repeated, tag = "8", packed = "false")]
    pub buff_list: Vec<u32>,
}

impl crate::packet::Required for Userchallengeinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Usersimpleinfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub lv: u32,
    #[prost(message, required, tag = "4")]
    pub display: Displayinfo,
}

impl crate::packet::Required for Usersimpleinfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct UserGuildInfo {
    #[prost(uint32, required, tag = "1")]
    pub donate_count: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub donate_tasks: Vec<u32>,
    #[prost(uint32, required, tag = "3")]
    pub benefit_time: u32,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub tech_id: Vec<u32>,
    #[prost(uint32, required, tag = "5")]
    pub weekly_task_flag: u32,
    #[prost(uint32, required, tag = "6")]
    pub extra_donate: u32,
    #[prost(uint32, required, tag = "7")]
    pub extra_operation: u32,
}

impl crate::packet::Required for UserGuildInfo {
    const REQUIRED: &'static [u32] = &[1, 3, 5, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Visitor {
    #[prost(string, required, tag = "1")]
    pub name: String,
    #[prost(uint32, required, tag = "2")]
    pub ship_template: u32,
    #[prost(uint32, required, tag = "3")]
    pub ship_skin: u32,
}

impl crate::packet::Required for Visitor {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WeeklyInfo {
    #[prost(message, repeated, tag = "1")]
    pub task: Vec<WeeklyTask>,
    #[prost(uint32, required, tag = "2")]
    pub pt: u32,
    #[prost(uint32, required, tag = "3")]
    pub reward_lv: u32,
}

impl crate::packet::Required for WeeklyInfo {
    const REQUIRED: &'static [u32] = &[2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WeeklyTask {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub progress: u32,
}

impl crate::packet::Required for WeeklyTask {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WorldbossInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub template_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub lv: u32,
    #[prost(uint32, required, tag = "4")]
    pub hp: u32,
    #[prost(uint32, required, tag = "5")]
    pub owner: u32,
    #[prost(uint32, required, tag = "6")]
    pub last_time: u32,
    #[prost(uint32, required, tag = "7")]
    pub kill_time: u32,
    #[prost(uint32, required, tag = "8")]
    pub fight_count: u32,
    #[prost(uint32, required, tag = "9")]
    pub rank_count: u32,
}

impl crate::packet::Required for WorldbossInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WorldbossRank {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(uint32, required, tag = "3")]
    pub damage: u32,
}

impl crate::packet::Required for WorldbossRank {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WorldbossSimple {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub hp: u32,
    #[prost(uint32, required, tag = "3")]
    pub rank_count: u32,
}

impl crate::packet::Required for WorldbossSimple {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Worldinfo {
    #[prost(uint32, required, tag = "1")]
    pub map_id: u32,
    #[prost(uint32, optional, tag = "2")]
    pub time: Option<u32>,
    #[prost(message, repeated, tag = "3")]
    pub group_list: Vec<Groupinchapter>,
    #[prost(uint32, optional, tag = "4")]
    pub round: Option<u32>,
    #[prost(uint32, optional, tag = "5")]
    pub task_finish_count: Option<u32>,
    #[prost(message, repeated, tag = "6")]
    pub task_list: Vec<TaskInfo>,
    #[prost(uint32, required, tag = "7")]
    pub submarine_state: u32,
    #[prost(message, repeated, tag = "8")]
    pub item_list: Vec<WorldItemInfo>,
    #[prost(message, repeated, tag = "9")]
    pub goods_list: Vec<GoodsInfo>,
    #[prost(uint32, required, tag = "11")]
    pub action_power: u32,
    #[prost(uint32, required, tag = "12")]
    pub action_power_extra: u32,
    #[prost(uint32, required, tag = "13")]
    pub last_recover_timestamp: u32,
    #[prost(uint32, required, tag = "14")]
    pub action_power_fetch_count: u32,
    #[prost(uint32, required, tag = "15")]
    pub last_change_group_timestamp: u32,
    #[prost(uint32, required, tag = "16")]
    pub enter_map_id: u32,
    #[prost(message, repeated, tag = "17")]
    pub cd_list: Vec<Idtimeinfo>,
    #[prost(message, repeated, tag = "18")]
    pub buff_list: Vec<BuffInfo>,
    #[prost(message, repeated, tag = "19")]
    pub chapter_list: Vec<Worldmapid>,
    #[prost(uint32, repeated, tag = "20", packed = "false")]
    pub sairen_chapter: Vec<u32>,
    #[prost(message, repeated, tag = "21")]
    pub month_boss: Vec<Kvdata>,
    #[prost(uint32, repeated, tag = "22", packed = "false")]
    pub random_map_id_list_by_auto: Vec<u32>,
}

impl crate::packet::Required for Worldinfo {
    const REQUIRED: &'static [u32] = &[1, 7, 11, 12, 13, 14, 15, 16];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Worlditeminfo {
    #[prost(uint32, required, tag = "1")]
    pub item_type: u32,
    #[prost(uint32, optional, tag = "2")]
    pub item_id: Option<u32>,
    #[prost(uint32, optional, tag = "3")]
    pub item_flag: Option<u32>,
    #[prost(uint32, optional, tag = "4")]
    pub item_data: Option<u32>,
    #[prost(uint32, repeated, tag = "5", packed = "false")]
    pub buff_list: Vec<u32>,
    #[prost(uint32, optional, tag = "6")]
    pub boss_hp: Option<u32>,
    #[prost(uint32, repeated, tag = "7", packed = "false")]
    pub effect_list: Vec<u32>,
}

impl crate::packet::Required for Worlditeminfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Worldmapid {
    #[prost(uint32, required, tag = "1")]
    pub random_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub template_id: u32,
}

impl crate::packet::Required for Worldmapid {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Worldposinfo {
    #[prost(message, required, tag = "1")]
    pub pos: Chaptercellpos,
    #[prost(message, repeated, tag = "2")]
    pub item_list: Vec<Worlditeminfo>,
}

impl crate::packet::Required for Worldposinfo {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Worldtarget {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(message, repeated, tag = "2")]
    pub process_list: Vec<WorldtargetProcess>,
}

impl crate::packet::Required for Worldtarget {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WorldtargetFetch {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub star_list: Vec<u32>,
}

impl crate::packet::Required for WorldtargetFetch {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WorldtargetProcess {
    #[prost(uint32, required, tag = "1")]
    pub trigger_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for WorldtargetProcess {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct WorldItemInfo {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, required, tag = "2")]
    pub count: u32,
}

impl crate::packet::Required for WorldItemInfo {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs11036 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs11036 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc11037 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc11037 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SkinIllus {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
    #[prost(uint32, repeated, tag = "2", packed = "false")]
    pub illus_list: Vec<u32>,
}

impl crate::packet::Required for SkinIllus {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs33411 {
    #[prost(uint32, required, tag = "1")]
    pub shop_type: u32,
    #[prost(message, repeated, tag = "2")]
    pub goods_list: Vec<Kvdata>,
}

impl crate::packet::Required for Cs33411 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc33412 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
    #[prost(message, repeated, tag = "2")]
    pub drop_list: Vec<Dropinfo>,
}

impl crate::packet::Required for Sc33412 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct SkillInfo {
    #[prost(uint32, required, tag = "1")]
    pub ship_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub skill_id: u32,
    #[prost(uint32, required, tag = "3")]
    pub skill_level: u32,
    #[prost(uint32, required, tag = "4")]
    pub skill_exp: u32,
    #[prost(uint32, required, tag = "5")]
    pub day_exp: u32,
    #[prost(uint32, required, tag = "6")]
    pub add_exp: u32,
}

impl crate::packet::Required for SkillInfo {
    const REQUIRED: &'static [u32] = &[1, 2, 3, 4, 5, 6];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc63316 {
    #[prost(message, repeated, tag = "1")]
    pub skill_info_list: Vec<SkillInfo>,
}

impl crate::packet::Required for Sc63316 {
    const REQUIRED: &'static [u32] = &[];
}

pub struct Descriptor {
    pub name: &'static str,
    pub decode: fn(&[u8]) -> Option<String>,
}

pub fn describe(packet_id: u16) -> Option<Descriptor> {
    match packet_id {
        10018 => Some(Descriptor {
            name: "CS_10018",
            decode: |bytes| {
                let message = <Cs10018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10019 => Some(Descriptor {
            name: "SC_10019",
            decode: |bytes| {
                let message = <Sc10019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10020 => Some(Descriptor {
            name: "CS_10020",
            decode: |bytes| {
                let message = <Cs10020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10021 => Some(Descriptor {
            name: "SC_10021",
            decode: |bytes| {
                let message = <Sc10021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10022 => Some(Descriptor {
            name: "CS_10022",
            decode: |bytes| {
                let message = <Cs10022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10023 => Some(Descriptor {
            name: "SC_10023",
            decode: |bytes| {
                let message = <Sc10023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10800 => Some(Descriptor {
            name: "CS_10800",
            decode: |bytes| {
                let message = <Cs10800 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10801 => Some(Descriptor {
            name: "SC_10801",
            decode: |bytes| {
                let message = <Sc10801 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10996 => Some(Descriptor {
            name: "CS_10996",
            decode: |bytes| {
                let message = <Cs10996 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10997 => Some(Descriptor {
            name: "SC_10997",
            decode: |bytes| {
                let message = <Sc10997 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12022 => Some(Descriptor {
            name: "CS_12022",
            decode: |bytes| {
                let message = <Cs12022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12023 => Some(Descriptor {
            name: "SC_12023",
            decode: |bytes| {
                let message = <Sc12023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12006 => Some(Descriptor {
            name: "CS_12006",
            decode: |bytes| {
                let message = <Cs12006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12007 => Some(Descriptor {
            name: "SC_12007",
            decode: |bytes| {
                let message = <Sc12007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12008 => Some(Descriptor {
            name: "CS_12008",
            decode: |bytes| {
                let message = <Cs12008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12009 => Some(Descriptor {
            name: "SC_12009",
            decode: |bytes| {
                let message = <Sc12009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12043 => Some(Descriptor {
            name: "CS_12043",
            decode: |bytes| {
                let message = <Cs12043 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12044 => Some(Descriptor {
            name: "SC_12044",
            decode: |bytes| {
                let message = <Sc12044 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12045 => Some(Descriptor {
            name: "CS_12045",
            decode: |bytes| {
                let message = <Cs12045 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12046 => Some(Descriptor {
            name: "SC_12046",
            decode: |bytes| {
                let message = <Sc12046 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12027 => Some(Descriptor {
            name: "CS_12027",
            decode: |bytes| {
                let message = <Cs12027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12028 => Some(Descriptor {
            name: "SC_12028",
            decode: |bytes| {
                let message = <Sc12028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12029 => Some(Descriptor {
            name: "CS_12029",
            decode: |bytes| {
                let message = <Cs12029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12030 => Some(Descriptor {
            name: "SC_12030",
            decode: |bytes| {
                let message = <Sc12030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12036 => Some(Descriptor {
            name: "CS_12036",
            decode: |bytes| {
                let message = <Cs12036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12037 => Some(Descriptor {
            name: "SC_12037",
            decode: |bytes| {
                let message = <Sc12037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12038 => Some(Descriptor {
            name: "CS_12038",
            decode: |bytes| {
                let message = <Cs12038 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12039 => Some(Descriptor {
            name: "SC_12039",
            decode: |bytes| {
                let message = <Sc12039 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12034 => Some(Descriptor {
            name: "CS_12034",
            decode: |bytes| {
                let message = <Cs12034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12035 => Some(Descriptor {
            name: "SC_12035",
            decode: |bytes| {
                let message = <Sc12035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12040 => Some(Descriptor {
            name: "CS_12040",
            decode: |bytes| {
                let message = <Cs12040 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12041 => Some(Descriptor {
            name: "SC_12041",
            decode: |bytes| {
                let message = <Sc12041 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12042 => Some(Descriptor {
            name: "SC_12042",
            decode: |bytes| {
                let message = <Sc12042 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12047 => Some(Descriptor {
            name: "CS_12047",
            decode: |bytes| {
                let message = <Cs12047 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12048 => Some(Descriptor {
            name: "SC_12048",
            decode: |bytes| {
                let message = <Sc12048 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13009 => Some(Descriptor {
            name: "CS_13009",
            decode: |bytes| {
                let message = <Cs13009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13010 => Some(Descriptor {
            name: "SC_13010",
            decode: |bytes| {
                let message = <Sc13010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13012 => Some(Descriptor {
            name: "CS_13012",
            decode: |bytes| {
                let message = <Cs13012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13013 => Some(Descriptor {
            name: "SC_13013",
            decode: |bytes| {
                let message = <Sc13013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13014 => Some(Descriptor {
            name: "CS_13014",
            decode: |bytes| {
                let message = <Cs13014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13015 => Some(Descriptor {
            name: "SC_13015",
            decode: |bytes| {
                let message = <Sc13015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13018 => Some(Descriptor {
            name: "CS_13018",
            decode: |bytes| {
                let message = <Cs13018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13019 => Some(Descriptor {
            name: "SC_13019",
            decode: |bytes| {
                let message = <Sc13019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13109 => Some(Descriptor {
            name: "CS_13109",
            decode: |bytes| {
                let message = <Cs13109 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13110 => Some(Descriptor {
            name: "SC_13110",
            decode: |bytes| {
                let message = <Sc13110 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13301 => Some(Descriptor {
            name: "CS_13301",
            decode: |bytes| {
                let message = <Cs13301 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13302 => Some(Descriptor {
            name: "SC_13302",
            decode: |bytes| {
                let message = <Sc13302 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13501 => Some(Descriptor {
            name: "CS_13501",
            decode: |bytes| {
                let message = <Cs13501 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13502 => Some(Descriptor {
            name: "SC_13502",
            decode: |bytes| {
                let message = <Sc13502 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13505 => Some(Descriptor {
            name: "CS_13505",
            decode: |bytes| {
                let message = <Cs13505 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13506 => Some(Descriptor {
            name: "SC_13506",
            decode: |bytes| {
                let message = <Sc13506 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13507 => Some(Descriptor {
            name: "CS_13507",
            decode: |bytes| {
                let message = <Cs13507 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13508 => Some(Descriptor {
            name: "SC_13508",
            decode: |bytes| {
                let message = <Sc13508 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18001 => Some(Descriptor {
            name: "CS_18001",
            decode: |bytes| {
                let message = <Cs18001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18002 => Some(Descriptor {
            name: "SC_18002",
            decode: |bytes| {
                let message = <Sc18002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18003 => Some(Descriptor {
            name: "CS_18003",
            decode: |bytes| {
                let message = <Cs18003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18004 => Some(Descriptor {
            name: "SC_18004",
            decode: |bytes| {
                let message = <Sc18004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18008 => Some(Descriptor {
            name: "CS_18008",
            decode: |bytes| {
                let message = <Cs18008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18009 => Some(Descriptor {
            name: "SC_18009",
            decode: |bytes| {
                let message = <Sc18009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18104 => Some(Descriptor {
            name: "CS_18104",
            decode: |bytes| {
                let message = <Cs18104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18105 => Some(Descriptor {
            name: "SC_18105",
            decode: |bytes| {
                let message = <Sc18105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12102 => Some(Descriptor {
            name: "CS_12102",
            decode: |bytes| {
                let message = <Cs12102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12103 => Some(Descriptor {
            name: "SC_12103",
            decode: |bytes| {
                let message = <Sc12103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12104 => Some(Descriptor {
            name: "CS_12104",
            decode: |bytes| {
                let message = <Cs12104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12105 => Some(Descriptor {
            name: "SC_12105",
            decode: |bytes| {
                let message = <Sc12105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12299 => Some(Descriptor {
            name: "CS_12299",
            decode: |bytes| {
                let message = <Cs12299 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60037 => Some(Descriptor {
            name: "CS_60037",
            decode: |bytes| {
                let message = <Cs60037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60000 => Some(Descriptor {
            name: "SC_60000",
            decode: |bytes| {
                let message = <Sc60000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60001 => Some(Descriptor {
            name: "CS_60001",
            decode: |bytes| {
                let message = <Cs60001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60002 => Some(Descriptor {
            name: "SC_60002",
            decode: |bytes| {
                let message = <Sc60002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60003 => Some(Descriptor {
            name: "CS_60003",
            decode: |bytes| {
                let message = <Cs60003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60004 => Some(Descriptor {
            name: "SC_60004",
            decode: |bytes| {
                let message = <Sc60004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60005 => Some(Descriptor {
            name: "CS_60005",
            decode: |bytes| {
                let message = <Cs60005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60006 => Some(Descriptor {
            name: "SC_60006",
            decode: |bytes| {
                let message = <Sc60006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60012 => Some(Descriptor {
            name: "CS_60012",
            decode: |bytes| {
                let message = <Cs60012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60013 => Some(Descriptor {
            name: "SC_60013",
            decode: |bytes| {
                let message = <Sc60013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60014 => Some(Descriptor {
            name: "CS_60014",
            decode: |bytes| {
                let message = <Cs60014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60015 => Some(Descriptor {
            name: "SC_60015",
            decode: |bytes| {
                let message = <Sc60015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60016 => Some(Descriptor {
            name: "CS_60016",
            decode: |bytes| {
                let message = <Cs60016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60017 => Some(Descriptor {
            name: "SC_60017",
            decode: |bytes| {
                let message = <Sc60017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60018 => Some(Descriptor {
            name: "CS_60018",
            decode: |bytes| {
                let message = <Cs60018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60019 => Some(Descriptor {
            name: "SC_60019",
            decode: |bytes| {
                let message = <Sc60019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60020 => Some(Descriptor {
            name: "CS_60020",
            decode: |bytes| {
                let message = <Cs60020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60021 => Some(Descriptor {
            name: "SC_60021",
            decode: |bytes| {
                let message = <Sc60021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60022 => Some(Descriptor {
            name: "CS_60022",
            decode: |bytes| {
                let message = <Cs60022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60023 => Some(Descriptor {
            name: "SC_60023",
            decode: |bytes| {
                let message = <Sc60023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60024 => Some(Descriptor {
            name: "CS_60024",
            decode: |bytes| {
                let message = <Cs60024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60025 => Some(Descriptor {
            name: "SC_60025",
            decode: |bytes| {
                let message = <Sc60025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60010 => Some(Descriptor {
            name: "CS_60010",
            decode: |bytes| {
                let message = <Cs60010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60011 => Some(Descriptor {
            name: "SC_60011",
            decode: |bytes| {
                let message = <Sc60011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60026 => Some(Descriptor {
            name: "CS_60026",
            decode: |bytes| {
                let message = <Cs60026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60027 => Some(Descriptor {
            name: "SC_60027",
            decode: |bytes| {
                let message = <Sc60027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60030 => Some(Descriptor {
            name: "SC_60030",
            decode: |bytes| {
                let message = <Sc60030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60031 => Some(Descriptor {
            name: "SC_60031",
            decode: |bytes| {
                let message = <Sc60031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60007 => Some(Descriptor {
            name: "CS_60007",
            decode: |bytes| {
                let message = <Cs60007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60008 => Some(Descriptor {
            name: "SC_60008",
            decode: |bytes| {
                let message = <Sc60008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62024 => Some(Descriptor {
            name: "CS_62024",
            decode: |bytes| {
                let message = <Cs62024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62025 => Some(Descriptor {
            name: "SC_62025",
            decode: |bytes| {
                let message = <Sc62025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60102 => Some(Descriptor {
            name: "CS_60102",
            decode: |bytes| {
                let message = <Cs60102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60103 => Some(Descriptor {
            name: "SC_60103",
            decode: |bytes| {
                let message = <Sc60103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60100 => Some(Descriptor {
            name: "CS_60100",
            decode: |bytes| {
                let message = <Cs60100 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60101 => Some(Descriptor {
            name: "SC_60101",
            decode: |bytes| {
                let message = <Sc60101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11401 => Some(Descriptor {
            name: "CS_11401",
            decode: |bytes| {
                let message = <Cs11401 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11402 => Some(Descriptor {
            name: "SC_11402",
            decode: |bytes| {
                let message = <Sc11402 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11515 => Some(Descriptor {
            name: "CS_11515",
            decode: |bytes| {
                let message = <Cs11515 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11516 => Some(Descriptor {
            name: "SC_11516",
            decode: |bytes| {
                let message = <Sc11516 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11501 => Some(Descriptor {
            name: "CS_11501",
            decode: |bytes| {
                let message = <Cs11501 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11502 => Some(Descriptor {
            name: "SC_11502",
            decode: |bytes| {
                let message = <Sc11502 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11504 => Some(Descriptor {
            name: "CS_11504",
            decode: |bytes| {
                let message = <Cs11504 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11505 => Some(Descriptor {
            name: "SC_11505",
            decode: |bytes| {
                let message = <Sc11505 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11506 => Some(Descriptor {
            name: "CS_11506",
            decode: |bytes| {
                let message = <Cs11506 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11507 => Some(Descriptor {
            name: "SC_11507",
            decode: |bytes| {
                let message = <Sc11507 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11508 => Some(Descriptor {
            name: "CS_11508",
            decode: |bytes| {
                let message = <Cs11508 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11509 => Some(Descriptor {
            name: "SC_11509",
            decode: |bytes| {
                let message = <Sc11509 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11510 => Some(Descriptor {
            name: "CS_11510",
            decode: |bytes| {
                let message = <Cs11510 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11513 => Some(Descriptor {
            name: "CS_11513",
            decode: |bytes| {
                let message = <Cs11513 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11514 => Some(Descriptor {
            name: "SC_11514",
            decode: |bytes| {
                let message = <Sc11514 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11601 => Some(Descriptor {
            name: "CS_11601",
            decode: |bytes| {
                let message = <Cs11601 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11602 => Some(Descriptor {
            name: "SC_11602",
            decode: |bytes| {
                let message = <Sc11602 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11603 => Some(Descriptor {
            name: "CS_11603",
            decode: |bytes| {
                let message = <Cs11603 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11604 => Some(Descriptor {
            name: "SC_11604",
            decode: |bytes| {
                let message = <Sc11604 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11605 => Some(Descriptor {
            name: "CS_11605",
            decode: |bytes| {
                let message = <Cs11605 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11606 => Some(Descriptor {
            name: "SC_11606",
            decode: |bytes| {
                let message = <Sc11606 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11609 => Some(Descriptor {
            name: "CS_11609",
            decode: |bytes| {
                let message = <Cs11609 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11610 => Some(Descriptor {
            name: "SC_11610",
            decode: |bytes| {
                let message = <Sc11610 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11712 => Some(Descriptor {
            name: "CS_11712",
            decode: |bytes| {
                let message = <Cs11712 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11713 => Some(Descriptor {
            name: "SC_11713",
            decode: |bytes| {
                let message = <Sc11713 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11753 => Some(Descriptor {
            name: "CS_11753",
            decode: |bytes| {
                let message = <Cs11753 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11754 => Some(Descriptor {
            name: "SC_11754",
            decode: |bytes| {
                let message = <Sc11754 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11607 => Some(Descriptor {
            name: "CS_11607",
            decode: |bytes| {
                let message = <Cs11607 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11608 => Some(Descriptor {
            name: "SC_11608",
            decode: |bytes| {
                let message = <Sc11608 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12202 => Some(Descriptor {
            name: "CS_12202",
            decode: |bytes| {
                let message = <Cs12202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12203 => Some(Descriptor {
            name: "SC_12203",
            decode: |bytes| {
                let message = <Sc12203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12204 => Some(Descriptor {
            name: "CS_12204",
            decode: |bytes| {
                let message = <Cs12204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12205 => Some(Descriptor {
            name: "SC_12205",
            decode: |bytes| {
                let message = <Sc12205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12206 => Some(Descriptor {
            name: "CS_12206",
            decode: |bytes| {
                let message = <Cs12206 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12207 => Some(Descriptor {
            name: "SC_12207",
            decode: |bytes| {
                let message = <Sc12207 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12208 => Some(Descriptor {
            name: "CS_12208",
            decode: |bytes| {
                let message = <Cs12208 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12209 => Some(Descriptor {
            name: "SC_12209",
            decode: |bytes| {
                let message = <Sc12209 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17107 => Some(Descriptor {
            name: "CS_17107",
            decode: |bytes| {
                let message = <Cs17107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17108 => Some(Descriptor {
            name: "SC_17108",
            decode: |bytes| {
                let message = <Sc17108 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11800 => Some(Descriptor {
            name: "CS_11800",
            decode: |bytes| {
                let message = <Cs11800 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11801 => Some(Descriptor {
            name: "SC_11801",
            decode: |bytes| {
                let message = <Sc11801 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33000 => Some(Descriptor {
            name: "CS_33000",
            decode: |bytes| {
                let message = <Cs33000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33001 => Some(Descriptor {
            name: "SC_33001",
            decode: |bytes| {
                let message = <Sc33001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12212 => Some(Descriptor {
            name: "CS_12212",
            decode: |bytes| {
                let message = <Cs12212 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12213 => Some(Descriptor {
            name: "SC_12213",
            decode: |bytes| {
                let message = <Sc12213 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11007 => Some(Descriptor {
            name: "CS_11007",
            decode: |bytes| {
                let message = <Cs11007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11008 => Some(Descriptor {
            name: "SC_11008",
            decode: |bytes| {
                let message = <Sc11008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11009 => Some(Descriptor {
            name: "CS_11009",
            decode: |bytes| {
                let message = <Cs11009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11010 => Some(Descriptor {
            name: "SC_11010",
            decode: |bytes| {
                let message = <Sc11010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11011 => Some(Descriptor {
            name: "CS_11011",
            decode: |bytes| {
                let message = <Cs11011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11012 => Some(Descriptor {
            name: "SC_11012",
            decode: |bytes| {
                let message = <Sc11012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11013 => Some(Descriptor {
            name: "CS_11013",
            decode: |bytes| {
                let message = <Cs11013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11014 => Some(Descriptor {
            name: "SC_11014",
            decode: |bytes| {
                let message = <Sc11014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11017 => Some(Descriptor {
            name: "CS_11017",
            decode: |bytes| {
                let message = <Cs11017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11018 => Some(Descriptor {
            name: "SC_11018",
            decode: |bytes| {
                let message = <Sc11018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11032 => Some(Descriptor {
            name: "CS_11032",
            decode: |bytes| {
                let message = <Cs11032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11033 => Some(Descriptor {
            name: "SC_11033",
            decode: |bytes| {
                let message = <Sc11033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26101 => Some(Descriptor {
            name: "CS_26101",
            decode: |bytes| {
                let message = <Cs26101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26102 => Some(Descriptor {
            name: "SC_26102",
            decode: |bytes| {
                let message = <Sc26102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26103 => Some(Descriptor {
            name: "CS_26103",
            decode: |bytes| {
                let message = <Cs26103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26104 => Some(Descriptor {
            name: "SC_26104",
            decode: |bytes| {
                let message = <Sc26104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26004 => Some(Descriptor {
            name: "CS_26004",
            decode: |bytes| {
                let message = <Cs26004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26005 => Some(Descriptor {
            name: "SC_26005",
            decode: |bytes| {
                let message = <Sc26005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26006 => Some(Descriptor {
            name: "CS_26006",
            decode: |bytes| {
                let message = <Cs26006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26007 => Some(Descriptor {
            name: "SC_26007",
            decode: |bytes| {
                let message = <Sc26007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26108 => Some(Descriptor {
            name: "CS_26108",
            decode: |bytes| {
                let message = <Cs26108 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26109 => Some(Descriptor {
            name: "SC_26109",
            decode: |bytes| {
                let message = <Sc26109 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26150 => Some(Descriptor {
            name: "CS_26150",
            decode: |bytes| {
                let message = <Cs26150 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26151 => Some(Descriptor {
            name: "SC_26151",
            decode: |bytes| {
                let message = <Sc26151 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26152 => Some(Descriptor {
            name: "CS_26152",
            decode: |bytes| {
                let message = <Cs26152 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26153 => Some(Descriptor {
            name: "SC_26153",
            decode: |bytes| {
                let message = <Sc26153 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26154 => Some(Descriptor {
            name: "CS_26154",
            decode: |bytes| {
                let message = <Cs26154 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26155 => Some(Descriptor {
            name: "SC_26155",
            decode: |bytes| {
                let message = <Sc26155 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26156 => Some(Descriptor {
            name: "CS_26156",
            decode: |bytes| {
                let message = <Cs26156 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26157 => Some(Descriptor {
            name: "SC_26157",
            decode: |bytes| {
                let message = <Sc26157 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26111 => Some(Descriptor {
            name: "CS_26111",
            decode: |bytes| {
                let message = <Cs26111 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26112 => Some(Descriptor {
            name: "SC_26112",
            decode: |bytes| {
                let message = <Sc26112 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26158 => Some(Descriptor {
            name: "CS_26158",
            decode: |bytes| {
                let message = <Cs26158 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26159 => Some(Descriptor {
            name: "SC_26159",
            decode: |bytes| {
                let message = <Sc26159 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26160 => Some(Descriptor {
            name: "CS_26160",
            decode: |bytes| {
                let message = <Cs26160 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26161 => Some(Descriptor {
            name: "SC_26161",
            decode: |bytes| {
                let message = <Sc26161 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26105 => Some(Descriptor {
            name: "CS_26105",
            decode: |bytes| {
                let message = <Cs26105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26110 => Some(Descriptor {
            name: "CS_26110",
            decode: |bytes| {
                let message = <Cs26110 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15300 => Some(Descriptor {
            name: "CS_15300",
            decode: |bytes| {
                let message = <Cs15300 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11000 => Some(Descriptor {
            name: "SC_11000",
            decode: |bytes| {
                let message = <Sc11000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11003 => Some(Descriptor {
            name: "SC_11003",
            decode: |bytes| {
                let message = <Sc11003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11004 => Some(Descriptor {
            name: "SC_11004",
            decode: |bytes| {
                let message = <Sc11004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22300 => Some(Descriptor {
            name: "SC_22300",
            decode: |bytes| {
                let message = <Sc22300 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11015 => Some(Descriptor {
            name: "SC_11015",
            decode: |bytes| {
                let message = <Sc11015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63315 => Some(Descriptor {
            name: "SC_63315",
            decode: |bytes| {
                let message = <Sc63315 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23098 => Some(Descriptor {
            name: "SC_23098",
            decode: |bytes| {
                let message = <Sc23098 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22001 => Some(Descriptor {
            name: "SC_22001",
            decode: |bytes| {
                let message = <Sc22001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22009 => Some(Descriptor {
            name: "CS_22009",
            decode: |bytes| {
                let message = <Cs22009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22010 => Some(Descriptor {
            name: "SC_22010",
            decode: |bytes| {
                let message = <Sc22010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22011 => Some(Descriptor {
            name: "CS_22011",
            decode: |bytes| {
                let message = <Cs22011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22012 => Some(Descriptor {
            name: "SC_22012",
            decode: |bytes| {
                let message = <Sc22012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22013 => Some(Descriptor {
            name: "SC_22013",
            decode: |bytes| {
                let message = <Sc22013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22014 => Some(Descriptor {
            name: "CS_22014",
            decode: |bytes| {
                let message = <Cs22014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22015 => Some(Descriptor {
            name: "SC_22015",
            decode: |bytes| {
                let message = <Sc22015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22201 => Some(Descriptor {
            name: "CS_22201",
            decode: |bytes| {
                let message = <Cs22201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22202 => Some(Descriptor {
            name: "SC_22202",
            decode: |bytes| {
                let message = <Sc22202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22203 => Some(Descriptor {
            name: "CS_22203",
            decode: |bytes| {
                let message = <Cs22203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22204 => Some(Descriptor {
            name: "SC_22204",
            decode: |bytes| {
                let message = <Sc22204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22302 => Some(Descriptor {
            name: "CS_22302",
            decode: |bytes| {
                let message = <Cs22302 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22303 => Some(Descriptor {
            name: "SC_22303",
            decode: |bytes| {
                let message = <Sc22303 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22304 => Some(Descriptor {
            name: "CS_22304",
            decode: |bytes| {
                let message = <Cs22304 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22305 => Some(Descriptor {
            name: "SC_22305",
            decode: |bytes| {
                let message = <Sc22305 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26120 => Some(Descriptor {
            name: "SC_26120",
            decode: |bytes| {
                let message = <Sc26120 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25001 => Some(Descriptor {
            name: "SC_25001",
            decode: |bytes| {
                let message = <Sc25001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17004 => Some(Descriptor {
            name: "SC_17004",
            decode: |bytes| {
                let message = <Sc17004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17001 => Some(Descriptor {
            name: "SC_17001",
            decode: |bytes| {
                let message = <Sc17001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12024 => Some(Descriptor {
            name: "SC_12024",
            decode: |bytes| {
                let message = <Sc12024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12001 => Some(Descriptor {
            name: "SC_12001",
            decode: |bytes| {
                let message = <Sc12001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12010 => Some(Descriptor {
            name: "SC_12010",
            decode: |bytes| {
                let message = <Sc12010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12101 => Some(Descriptor {
            name: "SC_12101",
            decode: |bytes| {
                let message = <Sc12101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12201 => Some(Descriptor {
            name: "SC_12201",
            decode: |bytes| {
                let message = <Sc12201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63000 => Some(Descriptor {
            name: "SC_63000",
            decode: |bytes| {
                let message = <Sc63000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63100 => Some(Descriptor {
            name: "SC_63100",
            decode: |bytes| {
                let message = <Sc63100 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64000 => Some(Descriptor {
            name: "SC_64000",
            decode: |bytes| {
                let message = <Sc64000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13001 => Some(Descriptor {
            name: "SC_13001",
            decode: |bytes| {
                let message = <Sc13001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13002 => Some(Descriptor {
            name: "SC_13002",
            decode: |bytes| {
                let message = <Sc13002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13201 => Some(Descriptor {
            name: "SC_13201",
            decode: |bytes| {
                let message = <Sc13201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16200 => Some(Descriptor {
            name: "SC_16200",
            decode: |bytes| {
                let message = <Sc16200 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33114 => Some(Descriptor {
            name: "SC_33114",
            decode: |bytes| {
                let message = <Sc33114 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13000 => Some(Descriptor {
            name: "SC_13000",
            decode: |bytes| {
                let message = <Sc13000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14001 => Some(Descriptor {
            name: "SC_14001",
            decode: |bytes| {
                let message = <Sc14001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14101 => Some(Descriptor {
            name: "SC_14101",
            decode: |bytes| {
                let message = <Sc14101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15001 => Some(Descriptor {
            name: "SC_15001",
            decode: |bytes| {
                let message = <Sc15001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20001 => Some(Descriptor {
            name: "SC_20001",
            decode: |bytes| {
                let message = <Sc20001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20002 => Some(Descriptor {
            name: "SC_20002",
            decode: |bytes| {
                let message = <Sc20002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20101 => Some(Descriptor {
            name: "SC_20101",
            decode: |bytes| {
                let message = <Sc20101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11200 => Some(Descriptor {
            name: "SC_11200",
            decode: |bytes| {
                let message = <Sc11200 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11202 => Some(Descriptor {
            name: "CS_11202",
            decode: |bytes| {
                let message = <Cs11202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11203 => Some(Descriptor {
            name: "SC_11203",
            decode: |bytes| {
                let message = <Sc11203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11204 => Some(Descriptor {
            name: "CS_11204",
            decode: |bytes| {
                let message = <Cs11204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11205 => Some(Descriptor {
            name: "SC_11205",
            decode: |bytes| {
                let message = <Sc11205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11206 => Some(Descriptor {
            name: "CS_11206",
            decode: |bytes| {
                let message = <Cs11206 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11207 => Some(Descriptor {
            name: "SC_11207",
            decode: |bytes| {
                let message = <Sc11207 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11208 => Some(Descriptor {
            name: "CS_11208",
            decode: |bytes| {
                let message = <Cs11208 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11209 => Some(Descriptor {
            name: "SC_11209",
            decode: |bytes| {
                let message = <Sc11209 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11214 => Some(Descriptor {
            name: "CS_11214",
            decode: |bytes| {
                let message = <Cs11214 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11215 => Some(Descriptor {
            name: "SC_11215",
            decode: |bytes| {
                let message = <Sc11215 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11216 => Some(Descriptor {
            name: "CS_11216",
            decode: |bytes| {
                let message = <Cs11216 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11217 => Some(Descriptor {
            name: "SC_11217",
            decode: |bytes| {
                let message = <Sc11217 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11213 => Some(Descriptor {
            name: "SC_11213",
            decode: |bytes| {
                let message = <Sc11213 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11201 => Some(Descriptor {
            name: "SC_11201",
            decode: |bytes| {
                let message = <Sc11201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20201 => Some(Descriptor {
            name: "SC_20201",
            decode: |bytes| {
                let message = <Sc20201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20202 => Some(Descriptor {
            name: "SC_20202",
            decode: |bytes| {
                let message = <Sc20202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20203 => Some(Descriptor {
            name: "SC_20203",
            decode: |bytes| {
                let message = <Sc20203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20204 => Some(Descriptor {
            name: "SC_20204",
            decode: |bytes| {
                let message = <Sc20204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19001 => Some(Descriptor {
            name: "SC_19001",
            decode: |bytes| {
                let message = <Sc19001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19002 => Some(Descriptor {
            name: "CS_19002",
            decode: |bytes| {
                let message = <Cs19002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19003 => Some(Descriptor {
            name: "SC_19003",
            decode: |bytes| {
                let message = <Sc19003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19004 => Some(Descriptor {
            name: "CS_19004",
            decode: |bytes| {
                let message = <Cs19004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19005 => Some(Descriptor {
            name: "SC_19005",
            decode: |bytes| {
                let message = <Sc19005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19006 => Some(Descriptor {
            name: "CS_19006",
            decode: |bytes| {
                let message = <Cs19006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19007 => Some(Descriptor {
            name: "SC_19007",
            decode: |bytes| {
                let message = <Sc19007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19009 => Some(Descriptor {
            name: "CS_19009",
            decode: |bytes| {
                let message = <Cs19009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19010 => Some(Descriptor {
            name: "SC_19010",
            decode: |bytes| {
                let message = <Sc19010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19011 => Some(Descriptor {
            name: "CS_19011",
            decode: |bytes| {
                let message = <Cs19011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19012 => Some(Descriptor {
            name: "SC_19012",
            decode: |bytes| {
                let message = <Sc19012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19013 => Some(Descriptor {
            name: "CS_19013",
            decode: |bytes| {
                let message = <Cs19013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19014 => Some(Descriptor {
            name: "SC_19014",
            decode: |bytes| {
                let message = <Sc19014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19008 => Some(Descriptor {
            name: "CS_19008",
            decode: |bytes| {
                let message = <Cs19008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19016 => Some(Descriptor {
            name: "CS_19016",
            decode: |bytes| {
                let message = <Cs19016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19017 => Some(Descriptor {
            name: "SC_19017",
            decode: |bytes| {
                let message = <Sc19017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19018 => Some(Descriptor {
            name: "CS_19018",
            decode: |bytes| {
                let message = <Cs19018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19019 => Some(Descriptor {
            name: "SC_19019",
            decode: |bytes| {
                let message = <Sc19019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19020 => Some(Descriptor {
            name: "CS_19020",
            decode: |bytes| {
                let message = <Cs19020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19021 => Some(Descriptor {
            name: "SC_19021",
            decode: |bytes| {
                let message = <Sc19021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19022 => Some(Descriptor {
            name: "CS_19022",
            decode: |bytes| {
                let message = <Cs19022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19023 => Some(Descriptor {
            name: "SC_19023",
            decode: |bytes| {
                let message = <Sc19023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19024 => Some(Descriptor {
            name: "CS_19024",
            decode: |bytes| {
                let message = <Cs19024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19025 => Some(Descriptor {
            name: "SC_19025",
            decode: |bytes| {
                let message = <Sc19025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19026 => Some(Descriptor {
            name: "CS_19026",
            decode: |bytes| {
                let message = <Cs19026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19027 => Some(Descriptor {
            name: "SC_19027",
            decode: |bytes| {
                let message = <Sc19027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19109 => Some(Descriptor {
            name: "CS_19109",
            decode: |bytes| {
                let message = <Cs19109 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19110 => Some(Descriptor {
            name: "SC_19110",
            decode: |bytes| {
                let message = <Sc19110 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19101 => Some(Descriptor {
            name: "CS_19101",
            decode: |bytes| {
                let message = <Cs19101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19102 => Some(Descriptor {
            name: "SC_19102",
            decode: |bytes| {
                let message = <Sc19102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19103 => Some(Descriptor {
            name: "CS_19103",
            decode: |bytes| {
                let message = <Cs19103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19104 => Some(Descriptor {
            name: "SC_19104",
            decode: |bytes| {
                let message = <Sc19104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28000 => Some(Descriptor {
            name: "SC_28000",
            decode: |bytes| {
                let message = <Sc28000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12031 => Some(Descriptor {
            name: "SC_12031",
            decode: |bytes| {
                let message = <Sc12031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30001 => Some(Descriptor {
            name: "SC_30001",
            decode: |bytes| {
                let message = <Sc30001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30101 => Some(Descriptor {
            name: "SC_30101",
            decode: |bytes| {
                let message = <Sc30101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50000 => Some(Descriptor {
            name: "SC_50000",
            decode: |bytes| {
                let message = <Sc50000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11210 => Some(Descriptor {
            name: "SC_11210",
            decode: |bytes| {
                let message = <Sc11210 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11300 => Some(Descriptor {
            name: "SC_11300",
            decode: |bytes| {
                let message = <Sc11300 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11002 => Some(Descriptor {
            name: "SC_11002",
            decode: |bytes| {
                let message = <Sc11002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23409 => Some(Descriptor {
            name: "CS_23409",
            decode: |bytes| {
                let message = <Cs23409 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23410 => Some(Descriptor {
            name: "SC_23410",
            decode: |bytes| {
                let message = <Sc23410 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23413 => Some(Descriptor {
            name: "CS_23413",
            decode: |bytes| {
                let message = <Cs23413 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23414 => Some(Descriptor {
            name: "SC_23414",
            decode: |bytes| {
                let message = <Sc23414 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23416 => Some(Descriptor {
            name: "CS_23416",
            decode: |bytes| {
                let message = <Cs23416 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23417 => Some(Descriptor {
            name: "SC_23417",
            decode: |bytes| {
                let message = <Sc23417 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23418 => Some(Descriptor {
            name: "CS_23418",
            decode: |bytes| {
                let message = <Cs23418 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23419 => Some(Descriptor {
            name: "SC_23419",
            decode: |bytes| {
                let message = <Sc23419 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23420 => Some(Descriptor {
            name: "CS_23420",
            decode: |bytes| {
                let message = <Cs23420 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23421 => Some(Descriptor {
            name: "SC_23421",
            decode: |bytes| {
                let message = <Sc23421 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23422 => Some(Descriptor {
            name: "CS_23422",
            decode: |bytes| {
                let message = <Cs23422 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23423 => Some(Descriptor {
            name: "SC_23423",
            decode: |bytes| {
                let message = <Sc23423 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23424 => Some(Descriptor {
            name: "CS_23424",
            decode: |bytes| {
                let message = <Cs23424 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23425 => Some(Descriptor {
            name: "SC_23425",
            decode: |bytes| {
                let message = <Sc23425 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23426 => Some(Descriptor {
            name: "CS_23426",
            decode: |bytes| {
                let message = <Cs23426 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23427 => Some(Descriptor {
            name: "SC_23427",
            decode: |bytes| {
                let message = <Sc23427 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23428 => Some(Descriptor {
            name: "CS_23428",
            decode: |bytes| {
                let message = <Cs23428 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23429 => Some(Descriptor {
            name: "SC_23429",
            decode: |bytes| {
                let message = <Sc23429 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23430 => Some(Descriptor {
            name: "CS_23430",
            decode: |bytes| {
                let message = <Cs23430 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23431 => Some(Descriptor {
            name: "SC_23431",
            decode: |bytes| {
                let message = <Sc23431 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23400 => Some(Descriptor {
            name: "SC_23400",
            decode: |bytes| {
                let message = <Sc23400 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23415 => Some(Descriptor {
            name: "SC_23415",
            decode: |bytes| {
                let message = <Sc23415 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10802 => Some(Descriptor {
            name: "CS_10802",
            decode: |bytes| {
                let message = <Cs10802 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        10803 => Some(Descriptor {
            name: "SC_10803",
            decode: |bytes| {
                let message = <Sc10803 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25002 => Some(Descriptor {
            name: "CS_25002",
            decode: |bytes| {
                let message = <Cs25002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25003 => Some(Descriptor {
            name: "SC_25003",
            decode: |bytes| {
                let message = <Sc25003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25004 => Some(Descriptor {
            name: "CS_25004",
            decode: |bytes| {
                let message = <Cs25004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25005 => Some(Descriptor {
            name: "SC_25005",
            decode: |bytes| {
                let message = <Sc25005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25006 => Some(Descriptor {
            name: "CS_25006",
            decode: |bytes| {
                let message = <Cs25006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25007 => Some(Descriptor {
            name: "SC_25007",
            decode: |bytes| {
                let message = <Sc25007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25008 => Some(Descriptor {
            name: "CS_25008",
            decode: |bytes| {
                let message = <Cs25008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25009 => Some(Descriptor {
            name: "SC_25009",
            decode: |bytes| {
                let message = <Sc25009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25010 => Some(Descriptor {
            name: "CS_25010",
            decode: |bytes| {
                let message = <Cs25010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25011 => Some(Descriptor {
            name: "SC_25011",
            decode: |bytes| {
                let message = <Sc25011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25012 => Some(Descriptor {
            name: "CS_25012",
            decode: |bytes| {
                let message = <Cs25012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25013 => Some(Descriptor {
            name: "SC_25013",
            decode: |bytes| {
                let message = <Sc25013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25014 => Some(Descriptor {
            name: "CS_25014",
            decode: |bytes| {
                let message = <Cs25014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25015 => Some(Descriptor {
            name: "SC_25015",
            decode: |bytes| {
                let message = <Sc25015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25016 => Some(Descriptor {
            name: "CS_25016",
            decode: |bytes| {
                let message = <Cs25016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25017 => Some(Descriptor {
            name: "SC_25017",
            decode: |bytes| {
                let message = <Sc25017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25018 => Some(Descriptor {
            name: "CS_25018",
            decode: |bytes| {
                let message = <Cs25018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25019 => Some(Descriptor {
            name: "SC_25019",
            decode: |bytes| {
                let message = <Sc25019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25020 => Some(Descriptor {
            name: "CS_25020",
            decode: |bytes| {
                let message = <Cs25020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25021 => Some(Descriptor {
            name: "SC_25021",
            decode: |bytes| {
                let message = <Sc25021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25022 => Some(Descriptor {
            name: "CS_25022",
            decode: |bytes| {
                let message = <Cs25022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25023 => Some(Descriptor {
            name: "SC_25023",
            decode: |bytes| {
                let message = <Sc25023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25024 => Some(Descriptor {
            name: "CS_25024",
            decode: |bytes| {
                let message = <Cs25024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25025 => Some(Descriptor {
            name: "SC_25025",
            decode: |bytes| {
                let message = <Sc25025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25026 => Some(Descriptor {
            name: "CS_25026",
            decode: |bytes| {
                let message = <Cs25026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25027 => Some(Descriptor {
            name: "SC_25027",
            decode: |bytes| {
                let message = <Sc25027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25028 => Some(Descriptor {
            name: "CS_25028",
            decode: |bytes| {
                let message = <Cs25028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25029 => Some(Descriptor {
            name: "SC_25029",
            decode: |bytes| {
                let message = <Sc25029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25030 => Some(Descriptor {
            name: "CS_25030",
            decode: |bytes| {
                let message = <Cs25030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25031 => Some(Descriptor {
            name: "SC_25031",
            decode: |bytes| {
                let message = <Sc25031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25032 => Some(Descriptor {
            name: "CS_25032",
            decode: |bytes| {
                let message = <Cs25032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25033 => Some(Descriptor {
            name: "SC_25033",
            decode: |bytes| {
                let message = <Sc25033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25034 => Some(Descriptor {
            name: "CS_25034",
            decode: |bytes| {
                let message = <Cs25034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25035 => Some(Descriptor {
            name: "SC_25035",
            decode: |bytes| {
                let message = <Sc25035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25037 => Some(Descriptor {
            name: "CS_25037",
            decode: |bytes| {
                let message = <Cs25037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25038 => Some(Descriptor {
            name: "SC_25038",
            decode: |bytes| {
                let message = <Sc25038 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26021 => Some(Descriptor {
            name: "CS_26021",
            decode: |bytes| {
                let message = <Cs26021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26022 => Some(Descriptor {
            name: "SC_26022",
            decode: |bytes| {
                let message = <Sc26022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26031 => Some(Descriptor {
            name: "CS_26031",
            decode: |bytes| {
                let message = <Cs26031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26032 => Some(Descriptor {
            name: "SC_26032",
            decode: |bytes| {
                let message = <Sc26032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26041 => Some(Descriptor {
            name: "CS_26041",
            decode: |bytes| {
                let message = <Cs26041 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26042 => Some(Descriptor {
            name: "SC_26042",
            decode: |bytes| {
                let message = <Sc26042 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26043 => Some(Descriptor {
            name: "CS_26043",
            decode: |bytes| {
                let message = <Cs26043 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26044 => Some(Descriptor {
            name: "SC_26044",
            decode: |bytes| {
                let message = <Sc26044 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25039 => Some(Descriptor {
            name: "SC_25039",
            decode: |bytes| {
                let message = <Sc25039 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        25036 => Some(Descriptor {
            name: "CS_25036",
            decode: |bytes| {
                let message = <Cs25036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28017 => Some(Descriptor {
            name: "CS_28017",
            decode: |bytes| {
                let message = <Cs28017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28018 => Some(Descriptor {
            name: "SC_28018",
            decode: |bytes| {
                let message = <Sc28018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28001 => Some(Descriptor {
            name: "CS_28001",
            decode: |bytes| {
                let message = <Cs28001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28002 => Some(Descriptor {
            name: "SC_28002",
            decode: |bytes| {
                let message = <Sc28002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28003 => Some(Descriptor {
            name: "CS_28003",
            decode: |bytes| {
                let message = <Cs28003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28004 => Some(Descriptor {
            name: "SC_28004",
            decode: |bytes| {
                let message = <Sc28004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28005 => Some(Descriptor {
            name: "CS_28005",
            decode: |bytes| {
                let message = <Cs28005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28006 => Some(Descriptor {
            name: "SC_28006",
            decode: |bytes| {
                let message = <Sc28006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28007 => Some(Descriptor {
            name: "CS_28007",
            decode: |bytes| {
                let message = <Cs28007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28008 => Some(Descriptor {
            name: "SC_28008",
            decode: |bytes| {
                let message = <Sc28008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28009 => Some(Descriptor {
            name: "CS_28009",
            decode: |bytes| {
                let message = <Cs28009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28010 => Some(Descriptor {
            name: "SC_28010",
            decode: |bytes| {
                let message = <Sc28010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28019 => Some(Descriptor {
            name: "CS_28019",
            decode: |bytes| {
                let message = <Cs28019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28020 => Some(Descriptor {
            name: "SC_28020",
            decode: |bytes| {
                let message = <Sc28020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28021 => Some(Descriptor {
            name: "CS_28021",
            decode: |bytes| {
                let message = <Cs28021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28022 => Some(Descriptor {
            name: "SC_28022",
            decode: |bytes| {
                let message = <Sc28022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28028 => Some(Descriptor {
            name: "CS_28028",
            decode: |bytes| {
                let message = <Cs28028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28029 => Some(Descriptor {
            name: "SC_28029",
            decode: |bytes| {
                let message = <Sc28029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28038 => Some(Descriptor {
            name: "CS_28038",
            decode: |bytes| {
                let message = <Cs28038 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28039 => Some(Descriptor {
            name: "SC_28039",
            decode: |bytes| {
                let message = <Sc28039 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28013 => Some(Descriptor {
            name: "CS_28013",
            decode: |bytes| {
                let message = <Cs28013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28014 => Some(Descriptor {
            name: "SC_28014",
            decode: |bytes| {
                let message = <Sc28014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28032 => Some(Descriptor {
            name: "CS_28032",
            decode: |bytes| {
                let message = <Cs28032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28033 => Some(Descriptor {
            name: "SC_28033",
            decode: |bytes| {
                let message = <Sc28033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28030 => Some(Descriptor {
            name: "CS_28030",
            decode: |bytes| {
                let message = <Cs28030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28031 => Some(Descriptor {
            name: "SC_28031",
            decode: |bytes| {
                let message = <Sc28031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28034 => Some(Descriptor {
            name: "CS_28034",
            decode: |bytes| {
                let message = <Cs28034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28035 => Some(Descriptor {
            name: "SC_28035",
            decode: |bytes| {
                let message = <Sc28035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28036 => Some(Descriptor {
            name: "CS_28036",
            decode: |bytes| {
                let message = <Cs28036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28037 => Some(Descriptor {
            name: "SC_28037",
            decode: |bytes| {
                let message = <Sc28037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12404 => Some(Descriptor {
            name: "CS_12404",
            decode: |bytes| {
                let message = <Cs12404 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12405 => Some(Descriptor {
            name: "SC_12405",
            decode: |bytes| {
                let message = <Sc12405 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28090 => Some(Descriptor {
            name: "CS_28090",
            decode: |bytes| {
                let message = <Cs28090 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12406 => Some(Descriptor {
            name: "CS_12406",
            decode: |bytes| {
                let message = <Cs12406 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12407 => Some(Descriptor {
            name: "SC_12407",
            decode: |bytes| {
                let message = <Sc12407 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12408 => Some(Descriptor {
            name: "CS_12408",
            decode: |bytes| {
                let message = <Cs12408 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12409 => Some(Descriptor {
            name: "SC_12409",
            decode: |bytes| {
                let message = <Sc12409 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12410 => Some(Descriptor {
            name: "CS_12410",
            decode: |bytes| {
                let message = <Cs12410 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12411 => Some(Descriptor {
            name: "SC_12411",
            decode: |bytes| {
                let message = <Sc12411 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24002 => Some(Descriptor {
            name: "CS_24002",
            decode: |bytes| {
                let message = <Cs24002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24003 => Some(Descriptor {
            name: "SC_24003",
            decode: |bytes| {
                let message = <Sc24003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24004 => Some(Descriptor {
            name: "CS_24004",
            decode: |bytes| {
                let message = <Cs24004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24005 => Some(Descriptor {
            name: "SC_24005",
            decode: |bytes| {
                let message = <Sc24005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24011 => Some(Descriptor {
            name: "CS_24011",
            decode: |bytes| {
                let message = <Cs24011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24012 => Some(Descriptor {
            name: "SC_24012",
            decode: |bytes| {
                let message = <Sc24012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24020 => Some(Descriptor {
            name: "CS_24020",
            decode: |bytes| {
                let message = <Cs24020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24021 => Some(Descriptor {
            name: "SC_24021",
            decode: |bytes| {
                let message = <Sc24021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24022 => Some(Descriptor {
            name: "CS_24022",
            decode: |bytes| {
                let message = <Cs24022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        24023 => Some(Descriptor {
            name: "SC_24023",
            decode: |bytes| {
                let message = <Sc24023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11705 => Some(Descriptor {
            name: "CS_11705",
            decode: |bytes| {
                let message = <Cs11705 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11706 => Some(Descriptor {
            name: "SC_11706",
            decode: |bytes| {
                let message = <Sc11706 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11710 => Some(Descriptor {
            name: "CS_11710",
            decode: |bytes| {
                let message = <Cs11710 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11711 => Some(Descriptor {
            name: "SC_11711",
            decode: |bytes| {
                let message = <Sc11711 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11751 => Some(Descriptor {
            name: "CS_11751",
            decode: |bytes| {
                let message = <Cs11751 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11752 => Some(Descriptor {
            name: "SC_11752",
            decode: |bytes| {
                let message = <Sc11752 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11755 => Some(Descriptor {
            name: "CS_11755",
            decode: |bytes| {
                let message = <Cs11755 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11756 => Some(Descriptor {
            name: "SC_11756",
            decode: |bytes| {
                let message = <Sc11756 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12002 => Some(Descriptor {
            name: "CS_12002",
            decode: |bytes| {
                let message = <Cs12002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12003 => Some(Descriptor {
            name: "SC_12003",
            decode: |bytes| {
                let message = <Sc12003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12004 => Some(Descriptor {
            name: "CS_12004",
            decode: |bytes| {
                let message = <Cs12004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12005 => Some(Descriptor {
            name: "SC_12005",
            decode: |bytes| {
                let message = <Sc12005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27000 => Some(Descriptor {
            name: "CS_27000",
            decode: |bytes| {
                let message = <Cs27000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27001 => Some(Descriptor {
            name: "SC_27001",
            decode: |bytes| {
                let message = <Sc27001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27002 => Some(Descriptor {
            name: "CS_27002",
            decode: |bytes| {
                let message = <Cs27002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27003 => Some(Descriptor {
            name: "SC_27003",
            decode: |bytes| {
                let message = <Sc27003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27004 => Some(Descriptor {
            name: "CS_27004",
            decode: |bytes| {
                let message = <Cs27004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27005 => Some(Descriptor {
            name: "SC_27005",
            decode: |bytes| {
                let message = <Sc27005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27006 => Some(Descriptor {
            name: "CS_27006",
            decode: |bytes| {
                let message = <Cs27006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27007 => Some(Descriptor {
            name: "SC_27007",
            decode: |bytes| {
                let message = <Sc27007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27008 => Some(Descriptor {
            name: "CS_27008",
            decode: |bytes| {
                let message = <Cs27008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27009 => Some(Descriptor {
            name: "SC_27009",
            decode: |bytes| {
                let message = <Sc27009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17509 => Some(Descriptor {
            name: "CS_17509",
            decode: |bytes| {
                let message = <Cs17509 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17510 => Some(Descriptor {
            name: "SC_17510",
            decode: |bytes| {
                let message = <Sc17510 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17511 => Some(Descriptor {
            name: "CS_17511",
            decode: |bytes| {
                let message = <Cs17511 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17512 => Some(Descriptor {
            name: "SC_17512",
            decode: |bytes| {
                let message = <Sc17512 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11720 => Some(Descriptor {
            name: "CS_11720",
            decode: |bytes| {
                let message = <Cs11720 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11721 => Some(Descriptor {
            name: "SC_11721",
            decode: |bytes| {
                let message = <Sc11721 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21014 => Some(Descriptor {
            name: "CS_21014",
            decode: |bytes| {
                let message = <Cs21014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21015 => Some(Descriptor {
            name: "SC_21015",
            decode: |bytes| {
                let message = <Sc21015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21016 => Some(Descriptor {
            name: "CS_21016",
            decode: |bytes| {
                let message = <Cs21016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21017 => Some(Descriptor {
            name: "SC_21017",
            decode: |bytes| {
                let message = <Sc21017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21018 => Some(Descriptor {
            name: "CS_21018",
            decode: |bytes| {
                let message = <Cs21018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21019 => Some(Descriptor {
            name: "SC_21019",
            decode: |bytes| {
                let message = <Sc21019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21020 => Some(Descriptor {
            name: "CS_21020",
            decode: |bytes| {
                let message = <Cs21020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21021 => Some(Descriptor {
            name: "SC_21021",
            decode: |bytes| {
                let message = <Sc21021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21024 => Some(Descriptor {
            name: "CS_21024",
            decode: |bytes| {
                let message = <Cs21024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21025 => Some(Descriptor {
            name: "SC_21025",
            decode: |bytes| {
                let message = <Sc21025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21026 => Some(Descriptor {
            name: "CS_21026",
            decode: |bytes| {
                let message = <Cs21026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21027 => Some(Descriptor {
            name: "SC_21027",
            decode: |bytes| {
                let message = <Sc21027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21030 => Some(Descriptor {
            name: "CS_21030",
            decode: |bytes| {
                let message = <Cs21030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21031 => Some(Descriptor {
            name: "SC_21031",
            decode: |bytes| {
                let message = <Sc21031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21200 => Some(Descriptor {
            name: "CS_21200",
            decode: |bytes| {
                let message = <Cs21200 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21201 => Some(Descriptor {
            name: "SC_21201",
            decode: |bytes| {
                let message = <Sc21201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21202 => Some(Descriptor {
            name: "CS_21202",
            decode: |bytes| {
                let message = <Cs21202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21203 => Some(Descriptor {
            name: "SC_21203",
            decode: |bytes| {
                let message = <Sc21203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21204 => Some(Descriptor {
            name: "CS_21204",
            decode: |bytes| {
                let message = <Cs21204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21205 => Some(Descriptor {
            name: "SC_21205",
            decode: |bytes| {
                let message = <Sc21205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21213 => Some(Descriptor {
            name: "CS_21213",
            decode: |bytes| {
                let message = <Cs21213 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21214 => Some(Descriptor {
            name: "SC_21214",
            decode: |bytes| {
                let message = <Sc21214 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21626 => Some(Descriptor {
            name: "CS_21626",
            decode: |bytes| {
                let message = <Cs21626 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21627 => Some(Descriptor {
            name: "SC_21627",
            decode: |bytes| {
                let message = <Sc21627 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21032 => Some(Descriptor {
            name: "CS_21032",
            decode: |bytes| {
                let message = <Cs21032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21033 => Some(Descriptor {
            name: "SC_21033",
            decode: |bytes| {
                let message = <Sc21033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21034 => Some(Descriptor {
            name: "CS_21034",
            decode: |bytes| {
                let message = <Cs21034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21035 => Some(Descriptor {
            name: "SC_21035",
            decode: |bytes| {
                let message = <Sc21035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21036 => Some(Descriptor {
            name: "CS_21036",
            decode: |bytes| {
                let message = <Cs21036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21037 => Some(Descriptor {
            name: "SC_21037",
            decode: |bytes| {
                let message = <Sc21037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21038 => Some(Descriptor {
            name: "CS_21038",
            decode: |bytes| {
                let message = <Cs21038 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21039 => Some(Descriptor {
            name: "SC_21039",
            decode: |bytes| {
                let message = <Sc21039 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28015 => Some(Descriptor {
            name: "CS_28015",
            decode: |bytes| {
                let message = <Cs28015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28016 => Some(Descriptor {
            name: "SC_28016",
            decode: |bytes| {
                let message = <Sc28016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26126 => Some(Descriptor {
            name: "CS_26126",
            decode: |bytes| {
                let message = <Cs26126 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26127 => Some(Descriptor {
            name: "SC_26127",
            decode: |bytes| {
                let message = <Sc26127 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26122 => Some(Descriptor {
            name: "CS_26122",
            decode: |bytes| {
                let message = <Cs26122 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26123 => Some(Descriptor {
            name: "SC_26123",
            decode: |bytes| {
                let message = <Sc26123 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26124 => Some(Descriptor {
            name: "CS_26124",
            decode: |bytes| {
                let message = <Cs26124 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26125 => Some(Descriptor {
            name: "SC_26125",
            decode: |bytes| {
                let message = <Sc26125 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26128 => Some(Descriptor {
            name: "CS_26128",
            decode: |bytes| {
                let message = <Cs26128 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26129 => Some(Descriptor {
            name: "SC_26129",
            decode: |bytes| {
                let message = <Sc26129 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50011 => Some(Descriptor {
            name: "CS_50011",
            decode: |bytes| {
                let message = <Cs50011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50012 => Some(Descriptor {
            name: "SC_50012",
            decode: |bytes| {
                let message = <Sc50012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50014 => Some(Descriptor {
            name: "CS_50014",
            decode: |bytes| {
                let message = <Cs50014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50015 => Some(Descriptor {
            name: "SC_50015",
            decode: |bytes| {
                let message = <Sc50015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50016 => Some(Descriptor {
            name: "CS_50016",
            decode: |bytes| {
                let message = <Cs50016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50017 => Some(Descriptor {
            name: "SC_50017",
            decode: |bytes| {
                let message = <Sc50017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50018 => Some(Descriptor {
            name: "CS_50018",
            decode: |bytes| {
                let message = <Cs50018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50019 => Some(Descriptor {
            name: "SC_50019",
            decode: |bytes| {
                let message = <Sc50019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50102 => Some(Descriptor {
            name: "CS_50102",
            decode: |bytes| {
                let message = <Cs50102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50101 => Some(Descriptor {
            name: "SC_50101",
            decode: |bytes| {
                let message = <Sc50101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50104 => Some(Descriptor {
            name: "SC_50104",
            decode: |bytes| {
                let message = <Sc50104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50105 => Some(Descriptor {
            name: "CS_50105",
            decode: |bytes| {
                let message = <Cs50105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50106 => Some(Descriptor {
            name: "SC_50106",
            decode: |bytes| {
                let message = <Sc50106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50107 => Some(Descriptor {
            name: "CS_50107",
            decode: |bytes| {
                let message = <Cs50107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50108 => Some(Descriptor {
            name: "SC_50108",
            decode: |bytes| {
                let message = <Sc50108 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50109 => Some(Descriptor {
            name: "CS_50109",
            decode: |bytes| {
                let message = <Cs50109 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50110 => Some(Descriptor {
            name: "SC_50110",
            decode: |bytes| {
                let message = <Sc50110 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50111 => Some(Descriptor {
            name: "CS_50111",
            decode: |bytes| {
                let message = <Cs50111 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50112 => Some(Descriptor {
            name: "SC_50112",
            decode: |bytes| {
                let message = <Sc50112 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50113 => Some(Descriptor {
            name: "CS_50113",
            decode: |bytes| {
                let message = <Cs50113 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50114 => Some(Descriptor {
            name: "SC_50114",
            decode: |bytes| {
                let message = <Sc50114 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11701 => Some(Descriptor {
            name: "CS_11701",
            decode: |bytes| {
                let message = <Cs11701 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11702 => Some(Descriptor {
            name: "SC_11702",
            decode: |bytes| {
                let message = <Sc11702 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11703 => Some(Descriptor {
            name: "CS_11703",
            decode: |bytes| {
                let message = <Cs11703 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11704 => Some(Descriptor {
            name: "SC_11704",
            decode: |bytes| {
                let message = <Sc11704 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11722 => Some(Descriptor {
            name: "CS_11722",
            decode: |bytes| {
                let message = <Cs11722 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11723 => Some(Descriptor {
            name: "SC_11723",
            decode: |bytes| {
                let message = <Sc11723 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17501 => Some(Descriptor {
            name: "CS_17501",
            decode: |bytes| {
                let message = <Cs17501 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17502 => Some(Descriptor {
            name: "SC_17502",
            decode: |bytes| {
                let message = <Sc17502 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17503 => Some(Descriptor {
            name: "CS_17503",
            decode: |bytes| {
                let message = <Cs17503 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17504 => Some(Descriptor {
            name: "SC_17504",
            decode: |bytes| {
                let message = <Sc17504 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17505 => Some(Descriptor {
            name: "CS_17505",
            decode: |bytes| {
                let message = <Cs17505 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17506 => Some(Descriptor {
            name: "SC_17506",
            decode: |bytes| {
                let message = <Sc17506 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17507 => Some(Descriptor {
            name: "CS_17507",
            decode: |bytes| {
                let message = <Cs17507 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17508 => Some(Descriptor {
            name: "SC_17508",
            decode: |bytes| {
                let message = <Sc17508 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33301 => Some(Descriptor {
            name: "CS_33301",
            decode: |bytes| {
                let message = <Cs33301 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33302 => Some(Descriptor {
            name: "SC_33302",
            decode: |bytes| {
                let message = <Sc33302 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33401 => Some(Descriptor {
            name: "CS_33401",
            decode: |bytes| {
                let message = <Cs33401 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33402 => Some(Descriptor {
            name: "SC_33402",
            decode: |bytes| {
                let message = <Sc33402 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33403 => Some(Descriptor {
            name: "CS_33403",
            decode: |bytes| {
                let message = <Cs33403 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33404 => Some(Descriptor {
            name: "SC_33404",
            decode: |bytes| {
                let message = <Sc33404 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33405 => Some(Descriptor {
            name: "CS_33405",
            decode: |bytes| {
                let message = <Cs33405 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33407 => Some(Descriptor {
            name: "CS_33407",
            decode: |bytes| {
                let message = <Cs33407 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33408 => Some(Descriptor {
            name: "SC_33408",
            decode: |bytes| {
                let message = <Sc33408 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33409 => Some(Descriptor {
            name: "CS_33409",
            decode: |bytes| {
                let message = <Cs33409 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33410 => Some(Descriptor {
            name: "SC_33410",
            decode: |bytes| {
                let message = <Sc33410 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33413 => Some(Descriptor {
            name: "CS_33413",
            decode: |bytes| {
                let message = <Cs33413 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33414 => Some(Descriptor {
            name: "SC_33414",
            decode: |bytes| {
                let message = <Sc33414 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33415 => Some(Descriptor {
            name: "CS_33415",
            decode: |bytes| {
                let message = <Cs33415 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33416 => Some(Descriptor {
            name: "SC_33416",
            decode: |bytes| {
                let message = <Sc33416 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17513 => Some(Descriptor {
            name: "CS_17513",
            decode: |bytes| {
                let message = <Cs17513 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17514 => Some(Descriptor {
            name: "SC_17514",
            decode: |bytes| {
                let message = <Sc17514 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21000 => Some(Descriptor {
            name: "CS_21000",
            decode: |bytes| {
                let message = <Cs21000 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21001 => Some(Descriptor {
            name: "SC_21001",
            decode: |bytes| {
                let message = <Sc21001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21006 => Some(Descriptor {
            name: "CS_21006",
            decode: |bytes| {
                let message = <Cs21006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21007 => Some(Descriptor {
            name: "SC_21007",
            decode: |bytes| {
                let message = <Sc21007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21601 => Some(Descriptor {
            name: "CS_21601",
            decode: |bytes| {
                let message = <Cs21601 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21602 => Some(Descriptor {
            name: "SC_21602",
            decode: |bytes| {
                let message = <Sc21602 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21603 => Some(Descriptor {
            name: "CS_21603",
            decode: |bytes| {
                let message = <Cs21603 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21604 => Some(Descriptor {
            name: "SC_21604",
            decode: |bytes| {
                let message = <Sc21604 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21605 => Some(Descriptor {
            name: "CS_21605",
            decode: |bytes| {
                let message = <Cs21605 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21606 => Some(Descriptor {
            name: "SC_21606",
            decode: |bytes| {
                let message = <Sc21606 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21607 => Some(Descriptor {
            name: "CS_21607",
            decode: |bytes| {
                let message = <Cs21607 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21608 => Some(Descriptor {
            name: "SC_21608",
            decode: |bytes| {
                let message = <Sc21608 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21611 => Some(Descriptor {
            name: "CS_21611",
            decode: |bytes| {
                let message = <Cs21611 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21612 => Some(Descriptor {
            name: "SC_21612",
            decode: |bytes| {
                let message = <Sc21612 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21613 => Some(Descriptor {
            name: "CS_21613",
            decode: |bytes| {
                let message = <Cs21613 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21614 => Some(Descriptor {
            name: "SC_21614",
            decode: |bytes| {
                let message = <Sc21614 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21609 => Some(Descriptor {
            name: "CS_21609",
            decode: |bytes| {
                let message = <Cs21609 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21610 => Some(Descriptor {
            name: "SC_21610",
            decode: |bytes| {
                let message = <Sc21610 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21621 => Some(Descriptor {
            name: "CS_21621",
            decode: |bytes| {
                let message = <Cs21621 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21622 => Some(Descriptor {
            name: "SC_21622",
            decode: |bytes| {
                let message = <Sc21622 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21624 => Some(Descriptor {
            name: "CS_21624",
            decode: |bytes| {
                let message = <Cs21624 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21625 => Some(Descriptor {
            name: "SC_21625",
            decode: |bytes| {
                let message = <Sc21625 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21630 => Some(Descriptor {
            name: "CS_21630",
            decode: |bytes| {
                let message = <Cs21630 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21631 => Some(Descriptor {
            name: "SC_21631",
            decode: |bytes| {
                let message = <Sc21631 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11023 => Some(Descriptor {
            name: "CS_11023",
            decode: |bytes| {
                let message = <Cs11023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11024 => Some(Descriptor {
            name: "SC_11024",
            decode: |bytes| {
                let message = <Sc11024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11025 => Some(Descriptor {
            name: "CS_11025",
            decode: |bytes| {
                let message = <Cs11025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11026 => Some(Descriptor {
            name: "SC_11026",
            decode: |bytes| {
                let message = <Sc11026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11027 => Some(Descriptor {
            name: "CS_11027",
            decode: |bytes| {
                let message = <Cs11027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11028 => Some(Descriptor {
            name: "SC_11028",
            decode: |bytes| {
                let message = <Sc11028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11029 => Some(Descriptor {
            name: "CS_11029",
            decode: |bytes| {
                let message = <Cs11029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11100 => Some(Descriptor {
            name: "CS_11100",
            decode: |bytes| {
                let message = <Cs11100 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11101 => Some(Descriptor {
            name: "SC_11101",
            decode: |bytes| {
                let message = <Sc11101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28011 => Some(Descriptor {
            name: "CS_28011",
            decode: |bytes| {
                let message = <Cs28011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28012 => Some(Descriptor {
            name: "SC_28012",
            decode: |bytes| {
                let message = <Sc28012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12400 => Some(Descriptor {
            name: "CS_12400",
            decode: |bytes| {
                let message = <Cs12400 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12401 => Some(Descriptor {
            name: "SC_12401",
            decode: |bytes| {
                let message = <Sc12401 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19105 => Some(Descriptor {
            name: "CS_19105",
            decode: |bytes| {
                let message = <Cs19105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19106 => Some(Descriptor {
            name: "SC_19106",
            decode: |bytes| {
                let message = <Sc19106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19107 => Some(Descriptor {
            name: "CS_19107",
            decode: |bytes| {
                let message = <Cs19107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19108 => Some(Descriptor {
            name: "SC_19108",
            decode: |bytes| {
                let message = <Sc19108 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19111 => Some(Descriptor {
            name: "CS_19111",
            decode: |bytes| {
                let message = <Cs19111 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19112 => Some(Descriptor {
            name: "SC_19112",
            decode: |bytes| {
                let message = <Sc19112 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19115 => Some(Descriptor {
            name: "CS_19115",
            decode: |bytes| {
                let message = <Cs19115 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19116 => Some(Descriptor {
            name: "SC_19116",
            decode: |bytes| {
                let message = <Sc19116 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19113 => Some(Descriptor {
            name: "CS_19113",
            decode: |bytes| {
                let message = <Cs19113 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19114 => Some(Descriptor {
            name: "SC_19114",
            decode: |bytes| {
                let message = <Sc19114 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19117 => Some(Descriptor {
            name: "CS_19117",
            decode: |bytes| {
                let message = <Cs19117 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19118 => Some(Descriptor {
            name: "SC_19118",
            decode: |bytes| {
                let message = <Sc19118 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19119 => Some(Descriptor {
            name: "CS_19119",
            decode: |bytes| {
                let message = <Cs19119 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19120 => Some(Descriptor {
            name: "SC_19120",
            decode: |bytes| {
                let message = <Sc19120 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19121 => Some(Descriptor {
            name: "CS_19121",
            decode: |bytes| {
                let message = <Cs19121 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19122 => Some(Descriptor {
            name: "SC_19122",
            decode: |bytes| {
                let message = <Sc19122 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19123 => Some(Descriptor {
            name: "CS_19123",
            decode: |bytes| {
                let message = <Cs19123 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19124 => Some(Descriptor {
            name: "SC_19124",
            decode: |bytes| {
                let message = <Sc19124 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19125 => Some(Descriptor {
            name: "CS_19125",
            decode: |bytes| {
                let message = <Cs19125 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19126 => Some(Descriptor {
            name: "SC_19126",
            decode: |bytes| {
                let message = <Sc19126 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19127 => Some(Descriptor {
            name: "CS_19127",
            decode: |bytes| {
                let message = <Cs19127 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19128 => Some(Descriptor {
            name: "SC_19128",
            decode: |bytes| {
                let message = <Sc19128 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19129 => Some(Descriptor {
            name: "CS_19129",
            decode: |bytes| {
                let message = <Cs19129 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19130 => Some(Descriptor {
            name: "SC_19130",
            decode: |bytes| {
                let message = <Sc19130 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11716 => Some(Descriptor {
            name: "CS_11716",
            decode: |bytes| {
                let message = <Cs11716 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11717 => Some(Descriptor {
            name: "SC_11717",
            decode: |bytes| {
                let message = <Sc11717 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11718 => Some(Descriptor {
            name: "CS_11718",
            decode: |bytes| {
                let message = <Cs11718 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11719 => Some(Descriptor {
            name: "SC_11719",
            decode: |bytes| {
                let message = <Sc11719 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11714 => Some(Descriptor {
            name: "CS_11714",
            decode: |bytes| {
                let message = <Cs11714 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11715 => Some(Descriptor {
            name: "SC_11715",
            decode: |bytes| {
                let message = <Sc11715 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21425 => Some(Descriptor {
            name: "CS_21425",
            decode: |bytes| {
                let message = <Cs21425 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21426 => Some(Descriptor {
            name: "SC_21426",
            decode: |bytes| {
                let message = <Sc21426 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21010 => Some(Descriptor {
            name: "CS_21010",
            decode: |bytes| {
                let message = <Cs21010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21011 => Some(Descriptor {
            name: "SC_21011",
            decode: |bytes| {
                let message = <Sc21011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21004 => Some(Descriptor {
            name: "CS_21004",
            decode: |bytes| {
                let message = <Cs21004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21005 => Some(Descriptor {
            name: "SC_21005",
            decode: |bytes| {
                let message = <Sc21005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14004 => Some(Descriptor {
            name: "CS_14004",
            decode: |bytes| {
                let message = <Cs14004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14005 => Some(Descriptor {
            name: "SC_14005",
            decode: |bytes| {
                let message = <Sc14005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14002 => Some(Descriptor {
            name: "CS_14002",
            decode: |bytes| {
                let message = <Cs14002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14003 => Some(Descriptor {
            name: "SC_14003",
            decode: |bytes| {
                let message = <Sc14003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14008 => Some(Descriptor {
            name: "CS_14008",
            decode: |bytes| {
                let message = <Cs14008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14009 => Some(Descriptor {
            name: "SC_14009",
            decode: |bytes| {
                let message = <Sc14009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14006 => Some(Descriptor {
            name: "CS_14006",
            decode: |bytes| {
                let message = <Cs14006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14007 => Some(Descriptor {
            name: "SC_14007",
            decode: |bytes| {
                let message = <Sc14007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14010 => Some(Descriptor {
            name: "CS_14010",
            decode: |bytes| {
                let message = <Cs14010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14011 => Some(Descriptor {
            name: "SC_14011",
            decode: |bytes| {
                let message = <Sc14011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14013 => Some(Descriptor {
            name: "CS_14013",
            decode: |bytes| {
                let message = <Cs14013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14014 => Some(Descriptor {
            name: "SC_14014",
            decode: |bytes| {
                let message = <Sc14014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14015 => Some(Descriptor {
            name: "CS_14015",
            decode: |bytes| {
                let message = <Cs14015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14016 => Some(Descriptor {
            name: "SC_14016",
            decode: |bytes| {
                let message = <Sc14016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14209 => Some(Descriptor {
            name: "CS_14209",
            decode: |bytes| {
                let message = <Cs14209 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14210 => Some(Descriptor {
            name: "SC_14210",
            decode: |bytes| {
                let message = <Sc14210 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15002 => Some(Descriptor {
            name: "CS_15002",
            decode: |bytes| {
                let message = <Cs15002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15003 => Some(Descriptor {
            name: "SC_15003",
            decode: |bytes| {
                let message = <Sc15003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15004 => Some(Descriptor {
            name: "CS_15004",
            decode: |bytes| {
                let message = <Cs15004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14201 => Some(Descriptor {
            name: "CS_14201",
            decode: |bytes| {
                let message = <Cs14201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14202 => Some(Descriptor {
            name: "SC_14202",
            decode: |bytes| {
                let message = <Sc14202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14203 => Some(Descriptor {
            name: "CS_14203",
            decode: |bytes| {
                let message = <Cs14203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14204 => Some(Descriptor {
            name: "SC_14204",
            decode: |bytes| {
                let message = <Sc14204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14205 => Some(Descriptor {
            name: "CS_14205",
            decode: |bytes| {
                let message = <Cs14205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14206 => Some(Descriptor {
            name: "SC_14206",
            decode: |bytes| {
                let message = <Sc14206 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14207 => Some(Descriptor {
            name: "CS_14207",
            decode: |bytes| {
                let message = <Cs14207 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        14208 => Some(Descriptor {
            name: "SC_14208",
            decode: |bytes| {
                let message = <Sc14208 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12402 => Some(Descriptor {
            name: "CS_12402",
            decode: |bytes| {
                let message = <Cs12402 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12403 => Some(Descriptor {
            name: "SC_12403",
            decode: |bytes| {
                let message = <Sc12403 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28026 => Some(Descriptor {
            name: "CS_28026",
            decode: |bytes| {
                let message = <Cs28026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28027 => Some(Descriptor {
            name: "SC_28027",
            decode: |bytes| {
                let message = <Sc28027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28023 => Some(Descriptor {
            name: "CS_28023",
            decode: |bytes| {
                let message = <Cs28023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28024 => Some(Descriptor {
            name: "SC_28024",
            decode: |bytes| {
                let message = <Sc28024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        28025 => Some(Descriptor {
            name: "SC_28025",
            decode: |bytes| {
                let message = <Sc28025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11016 => Some(Descriptor {
            name: "CS_11016",
            decode: |bytes| {
                let message = <Cs11016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11019 => Some(Descriptor {
            name: "CS_11019",
            decode: |bytes| {
                let message = <Cs11019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11020 => Some(Descriptor {
            name: "SC_11020",
            decode: |bytes| {
                let message = <Sc11020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11030 => Some(Descriptor {
            name: "CS_11030",
            decode: |bytes| {
                let message = <Cs11030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11031 => Some(Descriptor {
            name: "SC_11031",
            decode: |bytes| {
                let message = <Sc11031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11034 => Some(Descriptor {
            name: "CS_11034",
            decode: |bytes| {
                let message = <Cs11034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11035 => Some(Descriptor {
            name: "SC_11035",
            decode: |bytes| {
                let message = <Sc11035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11021 => Some(Descriptor {
            name: "CS_11021",
            decode: |bytes| {
                let message = <Cs11021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11022 => Some(Descriptor {
            name: "SC_11022",
            decode: |bytes| {
                let message = <Sc11022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30002 => Some(Descriptor {
            name: "CS_30002",
            decode: |bytes| {
                let message = <Cs30002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30003 => Some(Descriptor {
            name: "SC_30003",
            decode: |bytes| {
                let message = <Sc30003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30004 => Some(Descriptor {
            name: "CS_30004",
            decode: |bytes| {
                let message = <Cs30004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30005 => Some(Descriptor {
            name: "SC_30005",
            decode: |bytes| {
                let message = <Sc30005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30006 => Some(Descriptor {
            name: "CS_30006",
            decode: |bytes| {
                let message = <Cs30006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30007 => Some(Descriptor {
            name: "SC_30007",
            decode: |bytes| {
                let message = <Sc30007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30008 => Some(Descriptor {
            name: "CS_30008",
            decode: |bytes| {
                let message = <Cs30008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30009 => Some(Descriptor {
            name: "SC_30009",
            decode: |bytes| {
                let message = <Sc30009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30010 => Some(Descriptor {
            name: "CS_30010",
            decode: |bytes| {
                let message = <Cs30010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30011 => Some(Descriptor {
            name: "SC_30011",
            decode: |bytes| {
                let message = <Sc30011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30012 => Some(Descriptor {
            name: "CS_30012",
            decode: |bytes| {
                let message = <Cs30012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30013 => Some(Descriptor {
            name: "SC_30013",
            decode: |bytes| {
                let message = <Sc30013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30014 => Some(Descriptor {
            name: "CS_30014",
            decode: |bytes| {
                let message = <Cs30014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30015 => Some(Descriptor {
            name: "SC_30015",
            decode: |bytes| {
                let message = <Sc30015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30016 => Some(Descriptor {
            name: "CS_30016",
            decode: |bytes| {
                let message = <Cs30016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30017 => Some(Descriptor {
            name: "SC_30017",
            decode: |bytes| {
                let message = <Sc30017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30102 => Some(Descriptor {
            name: "CS_30102",
            decode: |bytes| {
                let message = <Cs30102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30103 => Some(Descriptor {
            name: "SC_30103",
            decode: |bytes| {
                let message = <Sc30103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30104 => Some(Descriptor {
            name: "CS_30104",
            decode: |bytes| {
                let message = <Cs30104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30105 => Some(Descriptor {
            name: "SC_30105",
            decode: |bytes| {
                let message = <Sc30105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16001 => Some(Descriptor {
            name: "CS_16001",
            decode: |bytes| {
                let message = <Cs16001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16002 => Some(Descriptor {
            name: "SC_16002",
            decode: |bytes| {
                let message = <Sc16002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16106 => Some(Descriptor {
            name: "CS_16106",
            decode: |bytes| {
                let message = <Cs16106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16107 => Some(Descriptor {
            name: "SC_16107",
            decode: |bytes| {
                let message = <Sc16107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16201 => Some(Descriptor {
            name: "CS_16201",
            decode: |bytes| {
                let message = <Cs16201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16202 => Some(Descriptor {
            name: "SC_16202",
            decode: |bytes| {
                let message = <Sc16202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22101 => Some(Descriptor {
            name: "CS_22101",
            decode: |bytes| {
                let message = <Cs22101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        22102 => Some(Descriptor {
            name: "SC_22102",
            decode: |bytes| {
                let message = <Sc22102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13003 => Some(Descriptor {
            name: "CS_13003",
            decode: |bytes| {
                let message = <Cs13003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13004 => Some(Descriptor {
            name: "SC_13004",
            decode: |bytes| {
                let message = <Sc13004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13005 => Some(Descriptor {
            name: "CS_13005",
            decode: |bytes| {
                let message = <Cs13005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13006 => Some(Descriptor {
            name: "SC_13006",
            decode: |bytes| {
                let message = <Sc13006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13007 => Some(Descriptor {
            name: "CS_13007",
            decode: |bytes| {
                let message = <Cs13007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13008 => Some(Descriptor {
            name: "SC_13008",
            decode: |bytes| {
                let message = <Sc13008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13016 => Some(Descriptor {
            name: "CS_13016",
            decode: |bytes| {
                let message = <Cs13016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13017 => Some(Descriptor {
            name: "SC_13017",
            decode: |bytes| {
                let message = <Sc13017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13111 => Some(Descriptor {
            name: "CS_13111",
            decode: |bytes| {
                let message = <Cs13111 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13112 => Some(Descriptor {
            name: "SC_13112",
            decode: |bytes| {
                let message = <Sc13112 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13101 => Some(Descriptor {
            name: "CS_13101",
            decode: |bytes| {
                let message = <Cs13101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13102 => Some(Descriptor {
            name: "SC_13102",
            decode: |bytes| {
                let message = <Sc13102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13503 => Some(Descriptor {
            name: "CS_13503",
            decode: |bytes| {
                let message = <Cs13503 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        13504 => Some(Descriptor {
            name: "SC_13504",
            decode: |bytes| {
                let message = <Sc13504 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18102 => Some(Descriptor {
            name: "CS_18102",
            decode: |bytes| {
                let message = <Cs18102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18103 => Some(Descriptor {
            name: "SC_18103",
            decode: |bytes| {
                let message = <Sc18103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18201 => Some(Descriptor {
            name: "CS_18201",
            decode: |bytes| {
                let message = <Cs18201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18202 => Some(Descriptor {
            name: "SC_18202",
            decode: |bytes| {
                let message = <Sc18202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18203 => Some(Descriptor {
            name: "CS_18203",
            decode: |bytes| {
                let message = <Cs18203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        18204 => Some(Descriptor {
            name: "SC_18204",
            decode: |bytes| {
                let message = <Sc18204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20005 => Some(Descriptor {
            name: "CS_20005",
            decode: |bytes| {
                let message = <Cs20005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20006 => Some(Descriptor {
            name: "SC_20006",
            decode: |bytes| {
                let message = <Sc20006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20007 => Some(Descriptor {
            name: "CS_20007",
            decode: |bytes| {
                let message = <Cs20007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20008 => Some(Descriptor {
            name: "SC_20008",
            decode: |bytes| {
                let message = <Sc20008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20009 => Some(Descriptor {
            name: "CS_20009",
            decode: |bytes| {
                let message = <Cs20009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20010 => Some(Descriptor {
            name: "SC_20010",
            decode: |bytes| {
                let message = <Sc20010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20011 => Some(Descriptor {
            name: "CS_20011",
            decode: |bytes| {
                let message = <Cs20011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20012 => Some(Descriptor {
            name: "SC_20012",
            decode: |bytes| {
                let message = <Sc20012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20013 => Some(Descriptor {
            name: "CS_20013",
            decode: |bytes| {
                let message = <Cs20013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20014 => Some(Descriptor {
            name: "SC_20014",
            decode: |bytes| {
                let message = <Sc20014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20003 => Some(Descriptor {
            name: "SC_20003",
            decode: |bytes| {
                let message = <Sc20003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20016 => Some(Descriptor {
            name: "CS_20016",
            decode: |bytes| {
                let message = <Cs20016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20017 => Some(Descriptor {
            name: "SC_20017",
            decode: |bytes| {
                let message = <Sc20017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20106 => Some(Descriptor {
            name: "CS_20106",
            decode: |bytes| {
                let message = <Cs20106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20107 => Some(Descriptor {
            name: "SC_20107",
            decode: |bytes| {
                let message = <Sc20107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20108 => Some(Descriptor {
            name: "CS_20108",
            decode: |bytes| {
                let message = <Cs20108 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20109 => Some(Descriptor {
            name: "SC_20109",
            decode: |bytes| {
                let message = <Sc20109 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20110 => Some(Descriptor {
            name: "CS_20110",
            decode: |bytes| {
                let message = <Cs20110 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20111 => Some(Descriptor {
            name: "SC_20111",
            decode: |bytes| {
                let message = <Sc20111 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20207 => Some(Descriptor {
            name: "CS_20207",
            decode: |bytes| {
                let message = <Cs20207 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20208 => Some(Descriptor {
            name: "SC_20208",
            decode: |bytes| {
                let message = <Sc20208 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20209 => Some(Descriptor {
            name: "CS_20209",
            decode: |bytes| {
                let message = <Cs20209 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20210 => Some(Descriptor {
            name: "SC_20210",
            decode: |bytes| {
                let message = <Sc20210 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40005 => Some(Descriptor {
            name: "CS_40005",
            decode: |bytes| {
                let message = <Cs40005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40006 => Some(Descriptor {
            name: "SC_40006",
            decode: |bytes| {
                let message = <Sc40006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62100 => Some(Descriptor {
            name: "CS_62100",
            decode: |bytes| {
                let message = <Cs62100 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62101 => Some(Descriptor {
            name: "SC_62101",
            decode: |bytes| {
                let message = <Sc62101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62029 => Some(Descriptor {
            name: "CS_62029",
            decode: |bytes| {
                let message = <Cs62029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62030 => Some(Descriptor {
            name: "SC_62030",
            decode: |bytes| {
                let message = <Sc62030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23001 => Some(Descriptor {
            name: "CS_23001",
            decode: |bytes| {
                let message = <Cs23001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23002 => Some(Descriptor {
            name: "SC_23002",
            decode: |bytes| {
                let message = <Sc23002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23003 => Some(Descriptor {
            name: "CS_23003",
            decode: |bytes| {
                let message = <Cs23003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23004 => Some(Descriptor {
            name: "SC_23004",
            decode: |bytes| {
                let message = <Sc23004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23005 => Some(Descriptor {
            name: "CS_23005",
            decode: |bytes| {
                let message = <Cs23005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23006 => Some(Descriptor {
            name: "SC_23006",
            decode: |bytes| {
                let message = <Sc23006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23007 => Some(Descriptor {
            name: "CS_23007",
            decode: |bytes| {
                let message = <Cs23007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23008 => Some(Descriptor {
            name: "SC_23008",
            decode: |bytes| {
                let message = <Sc23008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23009 => Some(Descriptor {
            name: "CS_23009",
            decode: |bytes| {
                let message = <Cs23009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23010 => Some(Descriptor {
            name: "SC_23010",
            decode: |bytes| {
                let message = <Sc23010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23011 => Some(Descriptor {
            name: "CS_23011",
            decode: |bytes| {
                let message = <Cs23011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23012 => Some(Descriptor {
            name: "SC_23012",
            decode: |bytes| {
                let message = <Sc23012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23013 => Some(Descriptor {
            name: "CS_23013",
            decode: |bytes| {
                let message = <Cs23013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23014 => Some(Descriptor {
            name: "SC_23014",
            decode: |bytes| {
                let message = <Sc23014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23015 => Some(Descriptor {
            name: "CS_23015",
            decode: |bytes| {
                let message = <Cs23015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23016 => Some(Descriptor {
            name: "SC_23016",
            decode: |bytes| {
                let message = <Sc23016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23017 => Some(Descriptor {
            name: "CS_23017",
            decode: |bytes| {
                let message = <Cs23017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23018 => Some(Descriptor {
            name: "SC_23018",
            decode: |bytes| {
                let message = <Sc23018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23019 => Some(Descriptor {
            name: "CS_23019",
            decode: |bytes| {
                let message = <Cs23019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23020 => Some(Descriptor {
            name: "SC_23020",
            decode: |bytes| {
                let message = <Sc23020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23021 => Some(Descriptor {
            name: "CS_23021",
            decode: |bytes| {
                let message = <Cs23021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23022 => Some(Descriptor {
            name: "SC_23022",
            decode: |bytes| {
                let message = <Sc23022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23023 => Some(Descriptor {
            name: "CS_23023",
            decode: |bytes| {
                let message = <Cs23023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23024 => Some(Descriptor {
            name: "SC_23024",
            decode: |bytes| {
                let message = <Sc23024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23025 => Some(Descriptor {
            name: "CS_23025",
            decode: |bytes| {
                let message = <Cs23025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23026 => Some(Descriptor {
            name: "SC_23026",
            decode: |bytes| {
                let message = <Sc23026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23027 => Some(Descriptor {
            name: "CS_23027",
            decode: |bytes| {
                let message = <Cs23027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23028 => Some(Descriptor {
            name: "SC_23028",
            decode: |bytes| {
                let message = <Sc23028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23029 => Some(Descriptor {
            name: "CS_23029",
            decode: |bytes| {
                let message = <Cs23029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23030 => Some(Descriptor {
            name: "SC_23030",
            decode: |bytes| {
                let message = <Sc23030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23103 => Some(Descriptor {
            name: "CS_23103",
            decode: |bytes| {
                let message = <Cs23103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23104 => Some(Descriptor {
            name: "SC_23104",
            decode: |bytes| {
                let message = <Sc23104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23106 => Some(Descriptor {
            name: "CS_23106",
            decode: |bytes| {
                let message = <Cs23106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23107 => Some(Descriptor {
            name: "SC_23107",
            decode: |bytes| {
                let message = <Sc23107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23113 => Some(Descriptor {
            name: "CS_23113",
            decode: |bytes| {
                let message = <Cs23113 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23114 => Some(Descriptor {
            name: "SC_23114",
            decode: |bytes| {
                let message = <Sc23114 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23402 => Some(Descriptor {
            name: "CS_23402",
            decode: |bytes| {
                let message = <Cs23402 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23403 => Some(Descriptor {
            name: "SC_23403",
            decode: |bytes| {
                let message = <Sc23403 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23405 => Some(Descriptor {
            name: "CS_23405",
            decode: |bytes| {
                let message = <Cs23405 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        23406 => Some(Descriptor {
            name: "SC_23406",
            decode: |bytes| {
                let message = <Sc23406 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27010 => Some(Descriptor {
            name: "CS_27010",
            decode: |bytes| {
                let message = <Cs27010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27011 => Some(Descriptor {
            name: "SC_27011",
            decode: |bytes| {
                let message = <Sc27011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27012 => Some(Descriptor {
            name: "CS_27012",
            decode: |bytes| {
                let message = <Cs27012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27013 => Some(Descriptor {
            name: "SC_27013",
            decode: |bytes| {
                let message = <Sc27013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27014 => Some(Descriptor {
            name: "CS_27014",
            decode: |bytes| {
                let message = <Cs27014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27015 => Some(Descriptor {
            name: "SC_27015",
            decode: |bytes| {
                let message = <Sc27015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27016 => Some(Descriptor {
            name: "CS_27016",
            decode: |bytes| {
                let message = <Cs27016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27017 => Some(Descriptor {
            name: "SC_27017",
            decode: |bytes| {
                let message = <Sc27017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27019 => Some(Descriptor {
            name: "CS_27019",
            decode: |bytes| {
                let message = <Cs27019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27020 => Some(Descriptor {
            name: "SC_27020",
            decode: |bytes| {
                let message = <Sc27020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27023 => Some(Descriptor {
            name: "CS_27023",
            decode: |bytes| {
                let message = <Cs27023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27024 => Some(Descriptor {
            name: "SC_27024",
            decode: |bytes| {
                let message = <Sc27024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27027 => Some(Descriptor {
            name: "CS_27027",
            decode: |bytes| {
                let message = <Cs27027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27028 => Some(Descriptor {
            name: "SC_27028",
            decode: |bytes| {
                let message = <Sc27028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27029 => Some(Descriptor {
            name: "CS_27029",
            decode: |bytes| {
                let message = <Cs27029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27030 => Some(Descriptor {
            name: "SC_27030",
            decode: |bytes| {
                let message = <Sc27030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27031 => Some(Descriptor {
            name: "CS_27031",
            decode: |bytes| {
                let message = <Cs27031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27032 => Some(Descriptor {
            name: "SC_27032",
            decode: |bytes| {
                let message = <Sc27032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27033 => Some(Descriptor {
            name: "CS_27033",
            decode: |bytes| {
                let message = <Cs27033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27034 => Some(Descriptor {
            name: "SC_27034",
            decode: |bytes| {
                let message = <Sc27034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27035 => Some(Descriptor {
            name: "CS_27035",
            decode: |bytes| {
                let message = <Cs27035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27036 => Some(Descriptor {
            name: "SC_27036",
            decode: |bytes| {
                let message = <Sc27036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27037 => Some(Descriptor {
            name: "CS_27037",
            decode: |bytes| {
                let message = <Cs27037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27038 => Some(Descriptor {
            name: "SC_27038",
            decode: |bytes| {
                let message = <Sc27038 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27039 => Some(Descriptor {
            name: "CS_27039",
            decode: |bytes| {
                let message = <Cs27039 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27040 => Some(Descriptor {
            name: "SC_27040",
            decode: |bytes| {
                let message = <Sc27040 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27041 => Some(Descriptor {
            name: "CS_27041",
            decode: |bytes| {
                let message = <Cs27041 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27042 => Some(Descriptor {
            name: "SC_27042",
            decode: |bytes| {
                let message = <Sc27042 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27043 => Some(Descriptor {
            name: "CS_27043",
            decode: |bytes| {
                let message = <Cs27043 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27044 => Some(Descriptor {
            name: "SC_27044",
            decode: |bytes| {
                let message = <Sc27044 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27045 => Some(Descriptor {
            name: "CS_27045",
            decode: |bytes| {
                let message = <Cs27045 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27046 => Some(Descriptor {
            name: "SC_27046",
            decode: |bytes| {
                let message = <Sc27046 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27047 => Some(Descriptor {
            name: "CS_27047",
            decode: |bytes| {
                let message = <Cs27047 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27048 => Some(Descriptor {
            name: "SC_27048",
            decode: |bytes| {
                let message = <Sc27048 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27049 => Some(Descriptor {
            name: "CS_27049",
            decode: |bytes| {
                let message = <Cs27049 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        27050 => Some(Descriptor {
            name: "SC_27050",
            decode: |bytes| {
                let message = <Sc27050 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12032 => Some(Descriptor {
            name: "CS_12032",
            decode: |bytes| {
                let message = <Cs12032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12033 => Some(Descriptor {
            name: "SC_12033",
            decode: |bytes| {
                let message = <Sc12033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12210 => Some(Descriptor {
            name: "CS_12210",
            decode: |bytes| {
                let message = <Cs12210 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12211 => Some(Descriptor {
            name: "SC_12211",
            decode: |bytes| {
                let message = <Sc12211 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21002 => Some(Descriptor {
            name: "CS_21002",
            decode: |bytes| {
                let message = <Cs21002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21003 => Some(Descriptor {
            name: "SC_21003",
            decode: |bytes| {
                let message = <Sc21003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21008 => Some(Descriptor {
            name: "CS_21008",
            decode: |bytes| {
                let message = <Cs21008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21009 => Some(Descriptor {
            name: "SC_21009",
            decode: |bytes| {
                let message = <Sc21009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21012 => Some(Descriptor {
            name: "CS_21012",
            decode: |bytes| {
                let message = <Cs21012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21013 => Some(Descriptor {
            name: "SC_21013",
            decode: |bytes| {
                let message = <Sc21013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21022 => Some(Descriptor {
            name: "CS_21022",
            decode: |bytes| {
                let message = <Cs21022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21023 => Some(Descriptor {
            name: "SC_21023",
            decode: |bytes| {
                let message = <Sc21023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21041 => Some(Descriptor {
            name: "CS_21041",
            decode: |bytes| {
                let message = <Cs21041 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21042 => Some(Descriptor {
            name: "SC_21042",
            decode: |bytes| {
                let message = <Sc21042 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21050 => Some(Descriptor {
            name: "CS_21050",
            decode: |bytes| {
                let message = <Cs21050 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21051 => Some(Descriptor {
            name: "SC_21051",
            decode: |bytes| {
                let message = <Sc21051 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21052 => Some(Descriptor {
            name: "CS_21052",
            decode: |bytes| {
                let message = <Cs21052 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21060 => Some(Descriptor {
            name: "CS_21060",
            decode: |bytes| {
                let message = <Cs21060 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21061 => Some(Descriptor {
            name: "SC_21061",
            decode: |bytes| {
                let message = <Sc21061 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21062 => Some(Descriptor {
            name: "CS_21062",
            decode: |bytes| {
                let message = <Cs21062 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21063 => Some(Descriptor {
            name: "SC_21063",
            decode: |bytes| {
                let message = <Sc21063 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21064 => Some(Descriptor {
            name: "CS_21064",
            decode: |bytes| {
                let message = <Cs21064 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21065 => Some(Descriptor {
            name: "SC_21065",
            decode: |bytes| {
                let message = <Sc21065 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21066 => Some(Descriptor {
            name: "CS_21066",
            decode: |bytes| {
                let message = <Cs21066 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21067 => Some(Descriptor {
            name: "SC_21067",
            decode: |bytes| {
                let message = <Sc21067 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21208 => Some(Descriptor {
            name: "CS_21208",
            decode: |bytes| {
                let message = <Cs21208 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21209 => Some(Descriptor {
            name: "CS_21209",
            decode: |bytes| {
                let message = <Cs21209 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21210 => Some(Descriptor {
            name: "SC_21210",
            decode: |bytes| {
                let message = <Sc21210 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21211 => Some(Descriptor {
            name: "CS_21211",
            decode: |bytes| {
                let message = <Cs21211 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21215 => Some(Descriptor {
            name: "CS_21215",
            decode: |bytes| {
                let message = <Cs21215 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21229 => Some(Descriptor {
            name: "CS_21229",
            decode: |bytes| {
                let message = <Cs21229 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21230 => Some(Descriptor {
            name: "CS_21230",
            decode: |bytes| {
                let message = <Cs21230 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21231 => Some(Descriptor {
            name: "SC_21231",
            decode: |bytes| {
                let message = <Sc21231 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21240 => Some(Descriptor {
            name: "CS_21240",
            decode: |bytes| {
                let message = <Cs21240 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21241 => Some(Descriptor {
            name: "SC_21241",
            decode: |bytes| {
                let message = <Sc21241 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21243 => Some(Descriptor {
            name: "CS_21243",
            decode: |bytes| {
                let message = <Cs21243 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21244 => Some(Descriptor {
            name: "SC_21244",
            decode: |bytes| {
                let message = <Sc21244 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21245 => Some(Descriptor {
            name: "CS_21245",
            decode: |bytes| {
                let message = <Cs21245 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21246 => Some(Descriptor {
            name: "SC_21246",
            decode: |bytes| {
                let message = <Sc21246 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21300 => Some(Descriptor {
            name: "CS_21300",
            decode: |bytes| {
                let message = <Cs21300 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21301 => Some(Descriptor {
            name: "SC_21301",
            decode: |bytes| {
                let message = <Sc21301 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21302 => Some(Descriptor {
            name: "CS_21302",
            decode: |bytes| {
                let message = <Cs21302 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21303 => Some(Descriptor {
            name: "SC_21303",
            decode: |bytes| {
                let message = <Sc21303 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21305 => Some(Descriptor {
            name: "CS_21305",
            decode: |bytes| {
                let message = <Cs21305 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21306 => Some(Descriptor {
            name: "SC_21306",
            decode: |bytes| {
                let message = <Sc21306 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21307 => Some(Descriptor {
            name: "CS_21307",
            decode: |bytes| {
                let message = <Cs21307 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21308 => Some(Descriptor {
            name: "SC_21308",
            decode: |bytes| {
                let message = <Sc21308 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21310 => Some(Descriptor {
            name: "CS_21310",
            decode: |bytes| {
                let message = <Cs21310 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21311 => Some(Descriptor {
            name: "SC_21311",
            decode: |bytes| {
                let message = <Sc21311 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21314 => Some(Descriptor {
            name: "SC_21314",
            decode: |bytes| {
                let message = <Sc21314 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21040 => Some(Descriptor {
            name: "SC_21040",
            decode: |bytes| {
                let message = <Sc21040 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21312 => Some(Descriptor {
            name: "CS_21312",
            decode: |bytes| {
                let message = <Cs21312 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21313 => Some(Descriptor {
            name: "SC_21313",
            decode: |bytes| {
                let message = <Sc21313 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21315 => Some(Descriptor {
            name: "CS_21315",
            decode: |bytes| {
                let message = <Cs21315 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21316 => Some(Descriptor {
            name: "SC_21316",
            decode: |bytes| {
                let message = <Sc21316 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21317 => Some(Descriptor {
            name: "CS_21317",
            decode: |bytes| {
                let message = <Cs21317 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21318 => Some(Descriptor {
            name: "SC_21318",
            decode: |bytes| {
                let message = <Sc21318 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21319 => Some(Descriptor {
            name: "CS_21319",
            decode: |bytes| {
                let message = <Cs21319 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21320 => Some(Descriptor {
            name: "SC_21320",
            decode: |bytes| {
                let message = <Sc21320 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21321 => Some(Descriptor {
            name: "CS_21321",
            decode: |bytes| {
                let message = <Cs21321 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21322 => Some(Descriptor {
            name: "SC_21322",
            decode: |bytes| {
                let message = <Sc21322 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21323 => Some(Descriptor {
            name: "CS_21323",
            decode: |bytes| {
                let message = <Cs21323 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21324 => Some(Descriptor {
            name: "SC_21324",
            decode: |bytes| {
                let message = <Sc21324 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21325 => Some(Descriptor {
            name: "SC_21325",
            decode: |bytes| {
                let message = <Sc21325 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21326 => Some(Descriptor {
            name: "CS_21326",
            decode: |bytes| {
                let message = <Cs21326 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21327 => Some(Descriptor {
            name: "SC_21327",
            decode: |bytes| {
                let message = <Sc21327 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21328 => Some(Descriptor {
            name: "CS_21328",
            decode: |bytes| {
                let message = <Cs21328 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21329 => Some(Descriptor {
            name: "SC_21329",
            decode: |bytes| {
                let message = <Sc21329 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21330 => Some(Descriptor {
            name: "CS_21330",
            decode: |bytes| {
                let message = <Cs21330 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21331 => Some(Descriptor {
            name: "SC_21331",
            decode: |bytes| {
                let message = <Sc21331 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21332 => Some(Descriptor {
            name: "CS_21332",
            decode: |bytes| {
                let message = <Cs21332 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21333 => Some(Descriptor {
            name: "SC_21333",
            decode: |bytes| {
                let message = <Sc21333 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21334 => Some(Descriptor {
            name: "CS_21334",
            decode: |bytes| {
                let message = <Cs21334 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21335 => Some(Descriptor {
            name: "SC_21335",
            decode: |bytes| {
                let message = <Sc21335 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21336 => Some(Descriptor {
            name: "CS_21336",
            decode: |bytes| {
                let message = <Cs21336 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21337 => Some(Descriptor {
            name: "SC_21337",
            decode: |bytes| {
                let message = <Sc21337 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21338 => Some(Descriptor {
            name: "CS_21338",
            decode: |bytes| {
                let message = <Cs21338 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21339 => Some(Descriptor {
            name: "SC_21339",
            decode: |bytes| {
                let message = <Sc21339 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21340 => Some(Descriptor {
            name: "CS_21340",
            decode: |bytes| {
                let message = <Cs21340 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21341 => Some(Descriptor {
            name: "SC_21341",
            decode: |bytes| {
                let message = <Sc21341 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21342 => Some(Descriptor {
            name: "SC_21342",
            decode: |bytes| {
                let message = <Sc21342 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21343 => Some(Descriptor {
            name: "CS_21343",
            decode: |bytes| {
                let message = <Cs21343 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21344 => Some(Descriptor {
            name: "SC_21344",
            decode: |bytes| {
                let message = <Sc21344 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21345 => Some(Descriptor {
            name: "CS_21345",
            decode: |bytes| {
                let message = <Cs21345 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21346 => Some(Descriptor {
            name: "SC_21346",
            decode: |bytes| {
                let message = <Sc21346 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21347 => Some(Descriptor {
            name: "CS_21347",
            decode: |bytes| {
                let message = <Cs21347 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21348 => Some(Descriptor {
            name: "SC_21348",
            decode: |bytes| {
                let message = <Sc21348 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21408 => Some(Descriptor {
            name: "CS_21408",
            decode: |bytes| {
                let message = <Cs21408 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21409 => Some(Descriptor {
            name: "SC_21409",
            decode: |bytes| {
                let message = <Sc21409 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21401 => Some(Descriptor {
            name: "CS_21401",
            decode: |bytes| {
                let message = <Cs21401 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21402 => Some(Descriptor {
            name: "SC_21402",
            decode: |bytes| {
                let message = <Sc21402 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21403 => Some(Descriptor {
            name: "CS_21403",
            decode: |bytes| {
                let message = <Cs21403 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21404 => Some(Descriptor {
            name: "SC_21404",
            decode: |bytes| {
                let message = <Sc21404 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21405 => Some(Descriptor {
            name: "CS_21405",
            decode: |bytes| {
                let message = <Cs21405 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21406 => Some(Descriptor {
            name: "SC_21406",
            decode: |bytes| {
                let message = <Sc21406 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21410 => Some(Descriptor {
            name: "CS_21410",
            decode: |bytes| {
                let message = <Cs21410 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21411 => Some(Descriptor {
            name: "SC_21411",
            decode: |bytes| {
                let message = <Sc21411 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21412 => Some(Descriptor {
            name: "CS_21412",
            decode: |bytes| {
                let message = <Cs21412 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21413 => Some(Descriptor {
            name: "SC_21413",
            decode: |bytes| {
                let message = <Sc21413 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21414 => Some(Descriptor {
            name: "CS_21414",
            decode: |bytes| {
                let message = <Cs21414 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21415 => Some(Descriptor {
            name: "SC_21415",
            decode: |bytes| {
                let message = <Sc21415 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21407 => Some(Descriptor {
            name: "SC_21407",
            decode: |bytes| {
                let message = <Sc21407 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21416 => Some(Descriptor {
            name: "CS_21416",
            decode: |bytes| {
                let message = <Cs21416 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21417 => Some(Descriptor {
            name: "SC_21417",
            decode: |bytes| {
                let message = <Sc21417 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21418 => Some(Descriptor {
            name: "CS_21418",
            decode: |bytes| {
                let message = <Cs21418 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21419 => Some(Descriptor {
            name: "SC_21419",
            decode: |bytes| {
                let message = <Sc21419 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21420 => Some(Descriptor {
            name: "CS_21420",
            decode: |bytes| {
                let message = <Cs21420 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21421 => Some(Descriptor {
            name: "SC_21421",
            decode: |bytes| {
                let message = <Sc21421 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21423 => Some(Descriptor {
            name: "CS_21423",
            decode: |bytes| {
                let message = <Cs21423 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21424 => Some(Descriptor {
            name: "SC_21424",
            decode: |bytes| {
                let message = <Sc21424 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21427 => Some(Descriptor {
            name: "CS_21427",
            decode: |bytes| {
                let message = <Cs21427 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21428 => Some(Descriptor {
            name: "SC_21428",
            decode: |bytes| {
                let message = <Sc21428 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21429 => Some(Descriptor {
            name: "CS_21429",
            decode: |bytes| {
                let message = <Cs21429 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21430 => Some(Descriptor {
            name: "SC_21430",
            decode: |bytes| {
                let message = <Sc21430 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21431 => Some(Descriptor {
            name: "CS_21431",
            decode: |bytes| {
                let message = <Cs21431 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21432 => Some(Descriptor {
            name: "SC_21432",
            decode: |bytes| {
                let message = <Sc21432 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21501 => Some(Descriptor {
            name: "CS_21501",
            decode: |bytes| {
                let message = <Cs21501 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21502 => Some(Descriptor {
            name: "SC_21502",
            decode: |bytes| {
                let message = <Sc21502 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21503 => Some(Descriptor {
            name: "CS_21503",
            decode: |bytes| {
                let message = <Cs21503 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21504 => Some(Descriptor {
            name: "SC_21504",
            decode: |bytes| {
                let message = <Sc21504 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21505 => Some(Descriptor {
            name: "CS_21505",
            decode: |bytes| {
                let message = <Cs21505 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21506 => Some(Descriptor {
            name: "SC_21506",
            decode: |bytes| {
                let message = <Sc21506 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21507 => Some(Descriptor {
            name: "CS_21507",
            decode: |bytes| {
                let message = <Cs21507 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21508 => Some(Descriptor {
            name: "SC_21508",
            decode: |bytes| {
                let message = <Sc21508 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21509 => Some(Descriptor {
            name: "CS_21509",
            decode: |bytes| {
                let message = <Cs21509 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21510 => Some(Descriptor {
            name: "SC_21510",
            decode: |bytes| {
                let message = <Sc21510 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21511 => Some(Descriptor {
            name: "CS_21511",
            decode: |bytes| {
                let message = <Cs21511 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21512 => Some(Descriptor {
            name: "SC_21512",
            decode: |bytes| {
                let message = <Sc21512 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21516 => Some(Descriptor {
            name: "CS_21516",
            decode: |bytes| {
                let message = <Cs21516 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21517 => Some(Descriptor {
            name: "SC_21517",
            decode: |bytes| {
                let message = <Sc21517 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21520 => Some(Descriptor {
            name: "CS_21520",
            decode: |bytes| {
                let message = <Cs21520 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21521 => Some(Descriptor {
            name: "SC_21521",
            decode: |bytes| {
                let message = <Sc21521 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21522 => Some(Descriptor {
            name: "CS_21522",
            decode: |bytes| {
                let message = <Cs21522 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21523 => Some(Descriptor {
            name: "SC_21523",
            decode: |bytes| {
                let message = <Sc21523 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21524 => Some(Descriptor {
            name: "CS_21524",
            decode: |bytes| {
                let message = <Cs21524 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21525 => Some(Descriptor {
            name: "SC_21525",
            decode: |bytes| {
                let message = <Sc21525 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21526 => Some(Descriptor {
            name: "CS_21526",
            decode: |bytes| {
                let message = <Cs21526 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21527 => Some(Descriptor {
            name: "SC_21527",
            decode: |bytes| {
                let message = <Sc21527 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21529 => Some(Descriptor {
            name: "CS_21529",
            decode: |bytes| {
                let message = <Cs21529 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21530 => Some(Descriptor {
            name: "SC_21530",
            decode: |bytes| {
                let message = <Sc21530 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21531 => Some(Descriptor {
            name: "CS_21531",
            decode: |bytes| {
                let message = <Cs21531 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21532 => Some(Descriptor {
            name: "SC_21532",
            decode: |bytes| {
                let message = <Sc21532 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21533 => Some(Descriptor {
            name: "CS_21533",
            decode: |bytes| {
                let message = <Cs21533 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21534 => Some(Descriptor {
            name: "SC_21534",
            decode: |bytes| {
                let message = <Sc21534 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21537 => Some(Descriptor {
            name: "CS_21537",
            decode: |bytes| {
                let message = <Cs21537 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21538 => Some(Descriptor {
            name: "SC_21538",
            decode: |bytes| {
                let message = <Sc21538 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21539 => Some(Descriptor {
            name: "CS_21539",
            decode: |bytes| {
                let message = <Cs21539 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21540 => Some(Descriptor {
            name: "SC_21540",
            decode: |bytes| {
                let message = <Sc21540 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21541 => Some(Descriptor {
            name: "CS_21541",
            decode: |bytes| {
                let message = <Cs21541 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21542 => Some(Descriptor {
            name: "SC_21542",
            decode: |bytes| {
                let message = <Sc21542 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21617 => Some(Descriptor {
            name: "CS_21617",
            decode: |bytes| {
                let message = <Cs21617 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21618 => Some(Descriptor {
            name: "SC_21618",
            decode: |bytes| {
                let message = <Sc21618 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21619 => Some(Descriptor {
            name: "CS_21619",
            decode: |bytes| {
                let message = <Cs21619 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21620 => Some(Descriptor {
            name: "SC_21620",
            decode: |bytes| {
                let message = <Sc21620 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21628 => Some(Descriptor {
            name: "CS_21628",
            decode: |bytes| {
                let message = <Cs21628 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21629 => Some(Descriptor {
            name: "SC_21629",
            decode: |bytes| {
                let message = <Sc21629 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21700 => Some(Descriptor {
            name: "CS_21700",
            decode: |bytes| {
                let message = <Cs21700 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21701 => Some(Descriptor {
            name: "SC_21701",
            decode: |bytes| {
                let message = <Sc21701 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21702 => Some(Descriptor {
            name: "CS_21702",
            decode: |bytes| {
                let message = <Cs21702 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        21703 => Some(Descriptor {
            name: "SC_21703",
            decode: |bytes| {
                let message = <Sc21703 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50001 => Some(Descriptor {
            name: "CS_50001",
            decode: |bytes| {
                let message = <Cs50001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50002 => Some(Descriptor {
            name: "SC_50002",
            decode: |bytes| {
                let message = <Sc50002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50003 => Some(Descriptor {
            name: "CS_50003",
            decode: |bytes| {
                let message = <Cs50003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50004 => Some(Descriptor {
            name: "SC_50004",
            decode: |bytes| {
                let message = <Sc50004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50006 => Some(Descriptor {
            name: "CS_50006",
            decode: |bytes| {
                let message = <Cs50006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50007 => Some(Descriptor {
            name: "SC_50007",
            decode: |bytes| {
                let message = <Sc50007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50008 => Some(Descriptor {
            name: "SC_50008",
            decode: |bytes| {
                let message = <Sc50008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50009 => Some(Descriptor {
            name: "CS_50009",
            decode: |bytes| {
                let message = <Cs50009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        50010 => Some(Descriptor {
            name: "SC_50010",
            decode: |bytes| {
                let message = <Sc50010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61001 => Some(Descriptor {
            name: "CS_61001",
            decode: |bytes| {
                let message = <Cs61001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61002 => Some(Descriptor {
            name: "SC_61002",
            decode: |bytes| {
                let message = <Sc61002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61003 => Some(Descriptor {
            name: "CS_61003",
            decode: |bytes| {
                let message = <Cs61003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61004 => Some(Descriptor {
            name: "SC_61004",
            decode: |bytes| {
                let message = <Sc61004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61005 => Some(Descriptor {
            name: "CS_61005",
            decode: |bytes| {
                let message = <Cs61005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61006 => Some(Descriptor {
            name: "SC_61006",
            decode: |bytes| {
                let message = <Sc61006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61007 => Some(Descriptor {
            name: "CS_61007",
            decode: |bytes| {
                let message = <Cs61007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61008 => Some(Descriptor {
            name: "SC_61008",
            decode: |bytes| {
                let message = <Sc61008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61009 => Some(Descriptor {
            name: "CS_61009",
            decode: |bytes| {
                let message = <Cs61009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61010 => Some(Descriptor {
            name: "SC_61010",
            decode: |bytes| {
                let message = <Sc61010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61011 => Some(Descriptor {
            name: "CS_61011",
            decode: |bytes| {
                let message = <Cs61011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61012 => Some(Descriptor {
            name: "SC_61012",
            decode: |bytes| {
                let message = <Sc61012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61013 => Some(Descriptor {
            name: "CS_61013",
            decode: |bytes| {
                let message = <Cs61013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61014 => Some(Descriptor {
            name: "SC_61014",
            decode: |bytes| {
                let message = <Sc61014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61015 => Some(Descriptor {
            name: "CS_61015",
            decode: |bytes| {
                let message = <Cs61015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61016 => Some(Descriptor {
            name: "SC_61016",
            decode: |bytes| {
                let message = <Sc61016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61017 => Some(Descriptor {
            name: "CS_61017",
            decode: |bytes| {
                let message = <Cs61017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61018 => Some(Descriptor {
            name: "SC_61018",
            decode: |bytes| {
                let message = <Sc61018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61019 => Some(Descriptor {
            name: "CS_61019",
            decode: |bytes| {
                let message = <Cs61019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61020 => Some(Descriptor {
            name: "SC_61020",
            decode: |bytes| {
                let message = <Sc61020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61023 => Some(Descriptor {
            name: "CS_61023",
            decode: |bytes| {
                let message = <Cs61023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61024 => Some(Descriptor {
            name: "SC_61024",
            decode: |bytes| {
                let message = <Sc61024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61025 => Some(Descriptor {
            name: "CS_61025",
            decode: |bytes| {
                let message = <Cs61025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61026 => Some(Descriptor {
            name: "SC_61026",
            decode: |bytes| {
                let message = <Sc61026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61027 => Some(Descriptor {
            name: "CS_61027",
            decode: |bytes| {
                let message = <Cs61027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61028 => Some(Descriptor {
            name: "SC_61028",
            decode: |bytes| {
                let message = <Sc61028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61029 => Some(Descriptor {
            name: "CS_61029",
            decode: |bytes| {
                let message = <Cs61029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61030 => Some(Descriptor {
            name: "SC_61030",
            decode: |bytes| {
                let message = <Sc61030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61031 => Some(Descriptor {
            name: "CS_61031",
            decode: |bytes| {
                let message = <Cs61031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61032 => Some(Descriptor {
            name: "SC_61032",
            decode: |bytes| {
                let message = <Sc61032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61033 => Some(Descriptor {
            name: "CS_61033",
            decode: |bytes| {
                let message = <Cs61033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61034 => Some(Descriptor {
            name: "SC_61034",
            decode: |bytes| {
                let message = <Sc61034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61035 => Some(Descriptor {
            name: "CS_61035",
            decode: |bytes| {
                let message = <Cs61035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61036 => Some(Descriptor {
            name: "SC_61036",
            decode: |bytes| {
                let message = <Sc61036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61037 => Some(Descriptor {
            name: "CS_61037",
            decode: |bytes| {
                let message = <Cs61037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        61038 => Some(Descriptor {
            name: "SC_61038",
            decode: |bytes| {
                let message = <Sc61038 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62002 => Some(Descriptor {
            name: "CS_62002",
            decode: |bytes| {
                let message = <Cs62002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62003 => Some(Descriptor {
            name: "SC_62003",
            decode: |bytes| {
                let message = <Sc62003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62007 => Some(Descriptor {
            name: "CS_62007",
            decode: |bytes| {
                let message = <Cs62007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62008 => Some(Descriptor {
            name: "SC_62008",
            decode: |bytes| {
                let message = <Sc62008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62009 => Some(Descriptor {
            name: "CS_62009",
            decode: |bytes| {
                let message = <Cs62009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62010 => Some(Descriptor {
            name: "SC_62010",
            decode: |bytes| {
                let message = <Sc62010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62011 => Some(Descriptor {
            name: "CS_62011",
            decode: |bytes| {
                let message = <Cs62011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62012 => Some(Descriptor {
            name: "SC_62012",
            decode: |bytes| {
                let message = <Sc62012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62005 => Some(Descriptor {
            name: "SC_62005",
            decode: |bytes| {
                let message = <Sc62005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62013 => Some(Descriptor {
            name: "CS_62013",
            decode: |bytes| {
                let message = <Cs62013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62014 => Some(Descriptor {
            name: "SC_62014",
            decode: |bytes| {
                let message = <Sc62014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62015 => Some(Descriptor {
            name: "CS_62015",
            decode: |bytes| {
                let message = <Cs62015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62016 => Some(Descriptor {
            name: "SC_62016",
            decode: |bytes| {
                let message = <Sc62016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62020 => Some(Descriptor {
            name: "CS_62020",
            decode: |bytes| {
                let message = <Cs62020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62021 => Some(Descriptor {
            name: "SC_62021",
            decode: |bytes| {
                let message = <Sc62021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62022 => Some(Descriptor {
            name: "CS_62022",
            decode: |bytes| {
                let message = <Cs62022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62023 => Some(Descriptor {
            name: "SC_62023",
            decode: |bytes| {
                let message = <Sc62023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63001 => Some(Descriptor {
            name: "CS_63001",
            decode: |bytes| {
                let message = <Cs63001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63002 => Some(Descriptor {
            name: "SC_63002",
            decode: |bytes| {
                let message = <Sc63002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        62018 => Some(Descriptor {
            name: "SC_62018",
            decode: |bytes| {
                let message = <Sc62018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63003 => Some(Descriptor {
            name: "CS_63003",
            decode: |bytes| {
                let message = <Cs63003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63004 => Some(Descriptor {
            name: "SC_63004",
            decode: |bytes| {
                let message = <Sc63004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63005 => Some(Descriptor {
            name: "CS_63005",
            decode: |bytes| {
                let message = <Cs63005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63006 => Some(Descriptor {
            name: "SC_63006",
            decode: |bytes| {
                let message = <Sc63006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63007 => Some(Descriptor {
            name: "CS_63007",
            decode: |bytes| {
                let message = <Cs63007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63008 => Some(Descriptor {
            name: "SC_63008",
            decode: |bytes| {
                let message = <Sc63008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63009 => Some(Descriptor {
            name: "CS_63009",
            decode: |bytes| {
                let message = <Cs63009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63010 => Some(Descriptor {
            name: "SC_63010",
            decode: |bytes| {
                let message = <Sc63010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63011 => Some(Descriptor {
            name: "CS_63011",
            decode: |bytes| {
                let message = <Cs63011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63012 => Some(Descriptor {
            name: "SC_63012",
            decode: |bytes| {
                let message = <Sc63012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63013 => Some(Descriptor {
            name: "CS_63013",
            decode: |bytes| {
                let message = <Cs63013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63014 => Some(Descriptor {
            name: "SC_63014",
            decode: |bytes| {
                let message = <Sc63014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63015 => Some(Descriptor {
            name: "CS_63015",
            decode: |bytes| {
                let message = <Cs63015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63016 => Some(Descriptor {
            name: "SC_63016",
            decode: |bytes| {
                let message = <Sc63016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64001 => Some(Descriptor {
            name: "CS_64001",
            decode: |bytes| {
                let message = <Cs64001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64002 => Some(Descriptor {
            name: "SC_64002",
            decode: |bytes| {
                let message = <Sc64002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64003 => Some(Descriptor {
            name: "CS_64003",
            decode: |bytes| {
                let message = <Cs64003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64004 => Some(Descriptor {
            name: "SC_64004",
            decode: |bytes| {
                let message = <Sc64004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64005 => Some(Descriptor {
            name: "CS_64005",
            decode: |bytes| {
                let message = <Cs64005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64006 => Some(Descriptor {
            name: "SC_64006",
            decode: |bytes| {
                let message = <Sc64006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64007 => Some(Descriptor {
            name: "CS_64007",
            decode: |bytes| {
                let message = <Cs64007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64008 => Some(Descriptor {
            name: "SC_64008",
            decode: |bytes| {
                let message = <Sc64008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63200 => Some(Descriptor {
            name: "CS_63200",
            decode: |bytes| {
                let message = <Cs63200 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63201 => Some(Descriptor {
            name: "SC_63201",
            decode: |bytes| {
                let message = <Sc63201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63202 => Some(Descriptor {
            name: "CS_63202",
            decode: |bytes| {
                let message = <Cs63202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63203 => Some(Descriptor {
            name: "SC_63203",
            decode: |bytes| {
                let message = <Sc63203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63204 => Some(Descriptor {
            name: "CS_63204",
            decode: |bytes| {
                let message = <Cs63204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63205 => Some(Descriptor {
            name: "SC_63205",
            decode: |bytes| {
                let message = <Sc63205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63206 => Some(Descriptor {
            name: "CS_63206",
            decode: |bytes| {
                let message = <Cs63206 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63207 => Some(Descriptor {
            name: "SC_63207",
            decode: |bytes| {
                let message = <Sc63207 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63208 => Some(Descriptor {
            name: "CS_63208",
            decode: |bytes| {
                let message = <Cs63208 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63209 => Some(Descriptor {
            name: "SC_63209",
            decode: |bytes| {
                let message = <Sc63209 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63210 => Some(Descriptor {
            name: "CS_63210",
            decode: |bytes| {
                let message = <Cs63210 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63211 => Some(Descriptor {
            name: "SC_63211",
            decode: |bytes| {
                let message = <Sc63211 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63212 => Some(Descriptor {
            name: "CS_63212",
            decode: |bytes| {
                let message = <Cs63212 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63213 => Some(Descriptor {
            name: "SC_63213",
            decode: |bytes| {
                let message = <Sc63213 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63214 => Some(Descriptor {
            name: "CS_63214",
            decode: |bytes| {
                let message = <Cs63214 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63215 => Some(Descriptor {
            name: "SC_63215",
            decode: |bytes| {
                let message = <Sc63215 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63301 => Some(Descriptor {
            name: "CS_63301",
            decode: |bytes| {
                let message = <Cs63301 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63302 => Some(Descriptor {
            name: "SC_63302",
            decode: |bytes| {
                let message = <Sc63302 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63303 => Some(Descriptor {
            name: "CS_63303",
            decode: |bytes| {
                let message = <Cs63303 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63304 => Some(Descriptor {
            name: "SC_63304",
            decode: |bytes| {
                let message = <Sc63304 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64009 => Some(Descriptor {
            name: "CS_64009",
            decode: |bytes| {
                let message = <Cs64009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64010 => Some(Descriptor {
            name: "SC_64010",
            decode: |bytes| {
                let message = <Sc64010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64990 => Some(Descriptor {
            name: "CS_64990",
            decode: |bytes| {
                let message = <Cs64990 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        64991 => Some(Descriptor {
            name: "SC_64991",
            decode: |bytes| {
                let message = <Sc64991 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        4465 => Some(Descriptor {
            name: "CS_70001",
            decode: |bytes| {
                let message = <Cs70001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        4466 => Some(Descriptor {
            name: "SC_70002",
            decode: |bytes| {
                let message = <Sc70002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        4467 => Some(Descriptor {
            name: "CS_70003",
            decode: |bytes| {
                let message = <Cs70003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        4468 => Some(Descriptor {
            name: "SC_70004",
            decode: |bytes| {
                let message = <Sc70004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        4469 => Some(Descriptor {
            name: "CS_70005",
            decode: |bytes| {
                let message = <Cs70005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        4470 => Some(Descriptor {
            name: "SC_70006",
            decode: |bytes| {
                let message = <Sc70006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63305 => Some(Descriptor {
            name: "CS_63305",
            decode: |bytes| {
                let message = <Cs63305 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63306 => Some(Descriptor {
            name: "SC_63306",
            decode: |bytes| {
                let message = <Sc63306 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63307 => Some(Descriptor {
            name: "CS_63307",
            decode: |bytes| {
                let message = <Cs63307 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63308 => Some(Descriptor {
            name: "SC_63308",
            decode: |bytes| {
                let message = <Sc63308 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63309 => Some(Descriptor {
            name: "CS_63309",
            decode: |bytes| {
                let message = <Cs63309 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63310 => Some(Descriptor {
            name: "SC_63310",
            decode: |bytes| {
                let message = <Sc63310 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63311 => Some(Descriptor {
            name: "CS_63311",
            decode: |bytes| {
                let message = <Cs63311 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63312 => Some(Descriptor {
            name: "SC_63312",
            decode: |bytes| {
                let message = <Sc63312 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63313 => Some(Descriptor {
            name: "CS_63313",
            decode: |bytes| {
                let message = <Cs63313 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63314 => Some(Descriptor {
            name: "SC_63314",
            decode: |bytes| {
                let message = <Sc63314 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63317 => Some(Descriptor {
            name: "CS_63317",
            decode: |bytes| {
                let message = <Cs63317 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63318 => Some(Descriptor {
            name: "SC_63318",
            decode: |bytes| {
                let message = <Sc63318 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63319 => Some(Descriptor {
            name: "CS_63319",
            decode: |bytes| {
                let message = <Cs63319 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63320 => Some(Descriptor {
            name: "SC_63320",
            decode: |bytes| {
                let message = <Sc63320 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29001 => Some(Descriptor {
            name: "CS_29001",
            decode: |bytes| {
                let message = <Cs29001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29002 => Some(Descriptor {
            name: "SC_29002",
            decode: |bytes| {
                let message = <Sc29002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29009 => Some(Descriptor {
            name: "CS_29009",
            decode: |bytes| {
                let message = <Cs29009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29010 => Some(Descriptor {
            name: "SC_29010",
            decode: |bytes| {
                let message = <Sc29010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29011 => Some(Descriptor {
            name: "CS_29011",
            decode: |bytes| {
                let message = <Cs29011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29012 => Some(Descriptor {
            name: "SC_29012",
            decode: |bytes| {
                let message = <Sc29012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29013 => Some(Descriptor {
            name: "CS_29013",
            decode: |bytes| {
                let message = <Cs29013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29014 => Some(Descriptor {
            name: "SC_29014",
            decode: |bytes| {
                let message = <Sc29014 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29015 => Some(Descriptor {
            name: "CS_29015",
            decode: |bytes| {
                let message = <Cs29015 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29016 => Some(Descriptor {
            name: "SC_29016",
            decode: |bytes| {
                let message = <Sc29016 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29003 => Some(Descriptor {
            name: "CS_29003",
            decode: |bytes| {
                let message = <Cs29003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29004 => Some(Descriptor {
            name: "SC_29004",
            decode: |bytes| {
                let message = <Sc29004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29005 => Some(Descriptor {
            name: "CS_29005",
            decode: |bytes| {
                let message = <Cs29005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29006 => Some(Descriptor {
            name: "SC_29006",
            decode: |bytes| {
                let message = <Sc29006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29007 => Some(Descriptor {
            name: "CS_29007",
            decode: |bytes| {
                let message = <Cs29007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29008 => Some(Descriptor {
            name: "SC_29008",
            decode: |bytes| {
                let message = <Sc29008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29017 => Some(Descriptor {
            name: "CS_29017",
            decode: |bytes| {
                let message = <Cs29017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29018 => Some(Descriptor {
            name: "SC_29018",
            decode: |bytes| {
                let message = <Sc29018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29019 => Some(Descriptor {
            name: "CS_29019",
            decode: |bytes| {
                let message = <Cs29019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29020 => Some(Descriptor {
            name: "SC_29020",
            decode: |bytes| {
                let message = <Sc29020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29021 => Some(Descriptor {
            name: "CS_29021",
            decode: |bytes| {
                let message = <Cs29021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29022 => Some(Descriptor {
            name: "SC_29022",
            decode: |bytes| {
                let message = <Sc29022 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29023 => Some(Descriptor {
            name: "CS_29023",
            decode: |bytes| {
                let message = <Cs29023 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29024 => Some(Descriptor {
            name: "SC_29024",
            decode: |bytes| {
                let message = <Sc29024 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29025 => Some(Descriptor {
            name: "CS_29025",
            decode: |bytes| {
                let message = <Cs29025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29026 => Some(Descriptor {
            name: "SC_29026",
            decode: |bytes| {
                let message = <Sc29026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29027 => Some(Descriptor {
            name: "CS_29027",
            decode: |bytes| {
                let message = <Cs29027 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29028 => Some(Descriptor {
            name: "SC_29028",
            decode: |bytes| {
                let message = <Sc29028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29030 => Some(Descriptor {
            name: "CS_29030",
            decode: |bytes| {
                let message = <Cs29030 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29031 => Some(Descriptor {
            name: "SC_29031",
            decode: |bytes| {
                let message = <Sc29031 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29032 => Some(Descriptor {
            name: "CS_29032",
            decode: |bytes| {
                let message = <Cs29032 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29033 => Some(Descriptor {
            name: "SC_29033",
            decode: |bytes| {
                let message = <Sc29033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29040 => Some(Descriptor {
            name: "CS_29040",
            decode: |bytes| {
                let message = <Cs29040 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29041 => Some(Descriptor {
            name: "SC_29041",
            decode: |bytes| {
                let message = <Sc29041 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29042 => Some(Descriptor {
            name: "CS_29042",
            decode: |bytes| {
                let message = <Cs29042 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29043 => Some(Descriptor {
            name: "SC_29043",
            decode: |bytes| {
                let message = <Sc29043 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29044 => Some(Descriptor {
            name: "CS_29044",
            decode: |bytes| {
                let message = <Cs29044 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29045 => Some(Descriptor {
            name: "SC_29045",
            decode: |bytes| {
                let message = <Sc29045 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29046 => Some(Descriptor {
            name: "CS_29046",
            decode: |bytes| {
                let message = <Cs29046 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29047 => Some(Descriptor {
            name: "SC_29047",
            decode: |bytes| {
                let message = <Sc29047 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29048 => Some(Descriptor {
            name: "CS_29048",
            decode: |bytes| {
                let message = <Cs29048 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29049 => Some(Descriptor {
            name: "SC_29049",
            decode: |bytes| {
                let message = <Sc29049 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29050 => Some(Descriptor {
            name: "CS_29050",
            decode: |bytes| {
                let message = <Cs29050 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29051 => Some(Descriptor {
            name: "SC_29051",
            decode: |bytes| {
                let message = <Sc29051 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29060 => Some(Descriptor {
            name: "CS_29060",
            decode: |bytes| {
                let message = <Cs29060 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29061 => Some(Descriptor {
            name: "SC_29061",
            decode: |bytes| {
                let message = <Sc29061 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29062 => Some(Descriptor {
            name: "CS_29062",
            decode: |bytes| {
                let message = <Cs29062 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29063 => Some(Descriptor {
            name: "SC_29063",
            decode: |bytes| {
                let message = <Sc29063 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29064 => Some(Descriptor {
            name: "CS_29064",
            decode: |bytes| {
                let message = <Cs29064 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29065 => Some(Descriptor {
            name: "SC_29065",
            decode: |bytes| {
                let message = <Sc29065 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29066 => Some(Descriptor {
            name: "CS_29066",
            decode: |bytes| {
                let message = <Cs29066 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29067 => Some(Descriptor {
            name: "SC_29067",
            decode: |bytes| {
                let message = <Sc29067 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29068 => Some(Descriptor {
            name: "CS_29068",
            decode: |bytes| {
                let message = <Cs29068 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29069 => Some(Descriptor {
            name: "SC_29069",
            decode: |bytes| {
                let message = <Sc29069 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29070 => Some(Descriptor {
            name: "CS_29070",
            decode: |bytes| {
                let message = <Cs29070 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29071 => Some(Descriptor {
            name: "SC_29071",
            decode: |bytes| {
                let message = <Sc29071 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29072 => Some(Descriptor {
            name: "CS_29072",
            decode: |bytes| {
                let message = <Cs29072 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29073 => Some(Descriptor {
            name: "SC_29073",
            decode: |bytes| {
                let message = <Sc29073 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29090 => Some(Descriptor {
            name: "CS_29090",
            decode: |bytes| {
                let message = <Cs29090 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29091 => Some(Descriptor {
            name: "SC_29091",
            decode: |bytes| {
                let message = <Sc29091 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29092 => Some(Descriptor {
            name: "CS_29092",
            decode: |bytes| {
                let message = <Cs29092 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29093 => Some(Descriptor {
            name: "SC_29093",
            decode: |bytes| {
                let message = <Sc29093 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29101 => Some(Descriptor {
            name: "CS_29101",
            decode: |bytes| {
                let message = <Cs29101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29102 => Some(Descriptor {
            name: "SC_29102",
            decode: |bytes| {
                let message = <Sc29102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29103 => Some(Descriptor {
            name: "CS_29103",
            decode: |bytes| {
                let message = <Cs29103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29104 => Some(Descriptor {
            name: "SC_29104",
            decode: |bytes| {
                let message = <Sc29104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29105 => Some(Descriptor {
            name: "CS_29105",
            decode: |bytes| {
                let message = <Cs29105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29106 => Some(Descriptor {
            name: "SC_29106",
            decode: |bytes| {
                let message = <Sc29106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29107 => Some(Descriptor {
            name: "CS_29107",
            decode: |bytes| {
                let message = <Cs29107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29108 => Some(Descriptor {
            name: "SC_29108",
            decode: |bytes| {
                let message = <Sc29108 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29120 => Some(Descriptor {
            name: "CS_29120",
            decode: |bytes| {
                let message = <Cs29120 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29121 => Some(Descriptor {
            name: "SC_29121",
            decode: |bytes| {
                let message = <Sc29121 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29122 => Some(Descriptor {
            name: "CS_29122",
            decode: |bytes| {
                let message = <Cs29122 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29123 => Some(Descriptor {
            name: "SC_29123",
            decode: |bytes| {
                let message = <Sc29123 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29124 => Some(Descriptor {
            name: "CS_29124",
            decode: |bytes| {
                let message = <Cs29124 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29125 => Some(Descriptor {
            name: "SC_29125",
            decode: |bytes| {
                let message = <Sc29125 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29126 => Some(Descriptor {
            name: "CS_29126",
            decode: |bytes| {
                let message = <Cs29126 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        29127 => Some(Descriptor {
            name: "SC_29127",
            decode: |bytes| {
                let message = <Sc29127 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33101 => Some(Descriptor {
            name: "CS_33101",
            decode: |bytes| {
                let message = <Cs33101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33102 => Some(Descriptor {
            name: "SC_33102",
            decode: |bytes| {
                let message = <Sc33102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33103 => Some(Descriptor {
            name: "CS_33103",
            decode: |bytes| {
                let message = <Cs33103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33104 => Some(Descriptor {
            name: "SC_33104",
            decode: |bytes| {
                let message = <Sc33104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33106 => Some(Descriptor {
            name: "CS_33106",
            decode: |bytes| {
                let message = <Cs33106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33107 => Some(Descriptor {
            name: "SC_33107",
            decode: |bytes| {
                let message = <Sc33107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33108 => Some(Descriptor {
            name: "CS_33108",
            decode: |bytes| {
                let message = <Cs33108 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33109 => Some(Descriptor {
            name: "SC_33109",
            decode: |bytes| {
                let message = <Sc33109 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33110 => Some(Descriptor {
            name: "CS_33110",
            decode: |bytes| {
                let message = <Cs33110 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33111 => Some(Descriptor {
            name: "SC_33111",
            decode: |bytes| {
                let message = <Sc33111 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33112 => Some(Descriptor {
            name: "CS_33112",
            decode: |bytes| {
                let message = <Cs33112 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33113 => Some(Descriptor {
            name: "SC_33113",
            decode: |bytes| {
                let message = <Sc33113 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33205 => Some(Descriptor {
            name: "CS_33205",
            decode: |bytes| {
                let message = <Cs33205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33206 => Some(Descriptor {
            name: "SC_33206",
            decode: |bytes| {
                let message = <Sc33206 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33207 => Some(Descriptor {
            name: "CS_33207",
            decode: |bytes| {
                let message = <Cs33207 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33208 => Some(Descriptor {
            name: "SC_33208",
            decode: |bytes| {
                let message = <Sc33208 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33509 => Some(Descriptor {
            name: "CS_33509",
            decode: |bytes| {
                let message = <Cs33509 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33510 => Some(Descriptor {
            name: "SC_33510",
            decode: |bytes| {
                let message = <Sc33510 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33602 => Some(Descriptor {
            name: "CS_33602",
            decode: |bytes| {
                let message = <Cs33602 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33603 => Some(Descriptor {
            name: "SC_33603",
            decode: |bytes| {
                let message = <Sc33603 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34001 => Some(Descriptor {
            name: "CS_34001",
            decode: |bytes| {
                let message = <Cs34001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34002 => Some(Descriptor {
            name: "SC_34002",
            decode: |bytes| {
                let message = <Sc34002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34003 => Some(Descriptor {
            name: "CS_34003",
            decode: |bytes| {
                let message = <Cs34003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34004 => Some(Descriptor {
            name: "SC_34004",
            decode: |bytes| {
                let message = <Sc34004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34501 => Some(Descriptor {
            name: "CS_34501",
            decode: |bytes| {
                let message = <Cs34501 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34502 => Some(Descriptor {
            name: "SC_34502",
            decode: |bytes| {
                let message = <Sc34502 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34503 => Some(Descriptor {
            name: "CS_34503",
            decode: |bytes| {
                let message = <Cs34503 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34504 => Some(Descriptor {
            name: "SC_34504",
            decode: |bytes| {
                let message = <Sc34504 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34505 => Some(Descriptor {
            name: "CS_34505",
            decode: |bytes| {
                let message = <Cs34505 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34506 => Some(Descriptor {
            name: "SC_34506",
            decode: |bytes| {
                let message = <Sc34506 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34509 => Some(Descriptor {
            name: "CS_34509",
            decode: |bytes| {
                let message = <Cs34509 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34510 => Some(Descriptor {
            name: "SC_34510",
            decode: |bytes| {
                let message = <Sc34510 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34511 => Some(Descriptor {
            name: "CS_34511",
            decode: |bytes| {
                let message = <Cs34511 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34512 => Some(Descriptor {
            name: "SC_34512",
            decode: |bytes| {
                let message = <Sc34512 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34513 => Some(Descriptor {
            name: "CS_34513",
            decode: |bytes| {
                let message = <Cs34513 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34514 => Some(Descriptor {
            name: "SC_34514",
            decode: |bytes| {
                let message = <Sc34514 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34515 => Some(Descriptor {
            name: "CS_34515",
            decode: |bytes| {
                let message = <Cs34515 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34516 => Some(Descriptor {
            name: "SC_34516",
            decode: |bytes| {
                let message = <Sc34516 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34517 => Some(Descriptor {
            name: "CS_34517",
            decode: |bytes| {
                let message = <Cs34517 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34518 => Some(Descriptor {
            name: "SC_34518",
            decode: |bytes| {
                let message = <Sc34518 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34519 => Some(Descriptor {
            name: "CS_34519",
            decode: |bytes| {
                let message = <Cs34519 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34520 => Some(Descriptor {
            name: "SC_34520",
            decode: |bytes| {
                let message = <Sc34520 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34527 => Some(Descriptor {
            name: "CS_34527",
            decode: |bytes| {
                let message = <Cs34527 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34528 => Some(Descriptor {
            name: "SC_34528",
            decode: |bytes| {
                let message = <Sc34528 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34521 => Some(Descriptor {
            name: "CS_34521",
            decode: |bytes| {
                let message = <Cs34521 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34522 => Some(Descriptor {
            name: "SC_34522",
            decode: |bytes| {
                let message = <Sc34522 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34523 => Some(Descriptor {
            name: "CS_34523",
            decode: |bytes| {
                let message = <Cs34523 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34524 => Some(Descriptor {
            name: "SC_34524",
            decode: |bytes| {
                let message = <Sc34524 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34525 => Some(Descriptor {
            name: "CS_34525",
            decode: |bytes| {
                let message = <Cs34525 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        34526 => Some(Descriptor {
            name: "SC_34526",
            decode: |bytes| {
                let message = <Sc34526 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17401 => Some(Descriptor {
            name: "CS_17401",
            decode: |bytes| {
                let message = <Cs17401 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17402 => Some(Descriptor {
            name: "SC_17402",
            decode: |bytes| {
                let message = <Sc17402 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17601 => Some(Descriptor {
            name: "CS_17601",
            decode: |bytes| {
                let message = <Cs17601 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17602 => Some(Descriptor {
            name: "SC_17602",
            decode: |bytes| {
                let message = <Sc17602 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17603 => Some(Descriptor {
            name: "CS_17603",
            decode: |bytes| {
                let message = <Cs17603 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17604 => Some(Descriptor {
            name: "SC_17604",
            decode: |bytes| {
                let message = <Sc17604 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17605 => Some(Descriptor {
            name: "CS_17605",
            decode: |bytes| {
                let message = <Cs17605 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17606 => Some(Descriptor {
            name: "SC_17606",
            decode: |bytes| {
                let message = <Sc17606 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17607 => Some(Descriptor {
            name: "CS_17607",
            decode: |bytes| {
                let message = <Cs17607 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17608 => Some(Descriptor {
            name: "SC_17608",
            decode: |bytes| {
                let message = <Sc17608 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26008 => Some(Descriptor {
            name: "CS_26008",
            decode: |bytes| {
                let message = <Cs26008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26001 => Some(Descriptor {
            name: "SC_26001",
            decode: |bytes| {
                let message = <Sc26001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26002 => Some(Descriptor {
            name: "CS_26002",
            decode: |bytes| {
                let message = <Cs26002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26003 => Some(Descriptor {
            name: "SC_26003",
            decode: |bytes| {
                let message = <Sc26003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12011 => Some(Descriptor {
            name: "CS_12011",
            decode: |bytes| {
                let message = <Cs12011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12012 => Some(Descriptor {
            name: "SC_12012",
            decode: |bytes| {
                let message = <Sc12012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12017 => Some(Descriptor {
            name: "CS_12017",
            decode: |bytes| {
                let message = <Cs12017 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12018 => Some(Descriptor {
            name: "SC_12018",
            decode: |bytes| {
                let message = <Sc12018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12020 => Some(Descriptor {
            name: "CS_12020",
            decode: |bytes| {
                let message = <Cs12020 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12021 => Some(Descriptor {
            name: "SC_12021",
            decode: |bytes| {
                let message = <Sc12021 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15006 => Some(Descriptor {
            name: "CS_15006",
            decode: |bytes| {
                let message = <Cs15006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15007 => Some(Descriptor {
            name: "SC_15007",
            decode: |bytes| {
                let message = <Sc15007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15008 => Some(Descriptor {
            name: "CS_15008",
            decode: |bytes| {
                let message = <Cs15008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15009 => Some(Descriptor {
            name: "SC_15009",
            decode: |bytes| {
                let message = <Sc15009 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15010 => Some(Descriptor {
            name: "CS_15010",
            decode: |bytes| {
                let message = <Cs15010 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15011 => Some(Descriptor {
            name: "SC_15011",
            decode: |bytes| {
                let message = <Sc15011 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15012 => Some(Descriptor {
            name: "CS_15012",
            decode: |bytes| {
                let message = <Cs15012 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        15013 => Some(Descriptor {
            name: "SC_15013",
            decode: |bytes| {
                let message = <Sc15013 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16205 => Some(Descriptor {
            name: "CS_16205",
            decode: |bytes| {
                let message = <Cs16205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        16206 => Some(Descriptor {
            name: "SC_16206",
            decode: |bytes| {
                let message = <Sc16206 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17005 => Some(Descriptor {
            name: "CS_17005",
            decode: |bytes| {
                let message = <Cs17005 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17006 => Some(Descriptor {
            name: "SC_17006",
            decode: |bytes| {
                let message = <Sc17006 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17101 => Some(Descriptor {
            name: "CS_17101",
            decode: |bytes| {
                let message = <Cs17101 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17102 => Some(Descriptor {
            name: "SC_17102",
            decode: |bytes| {
                let message = <Sc17102 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17103 => Some(Descriptor {
            name: "CS_17103",
            decode: |bytes| {
                let message = <Cs17103 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17104 => Some(Descriptor {
            name: "SC_17104",
            decode: |bytes| {
                let message = <Sc17104 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17105 => Some(Descriptor {
            name: "CS_17105",
            decode: |bytes| {
                let message = <Cs17105 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17106 => Some(Descriptor {
            name: "SC_17106",
            decode: |bytes| {
                let message = <Sc17106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17109 => Some(Descriptor {
            name: "CS_17109",
            decode: |bytes| {
                let message = <Cs17109 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17110 => Some(Descriptor {
            name: "SC_17110",
            decode: |bytes| {
                let message = <Sc17110 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17201 => Some(Descriptor {
            name: "CS_17201",
            decode: |bytes| {
                let message = <Cs17201 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17202 => Some(Descriptor {
            name: "SC_17202",
            decode: |bytes| {
                let message = <Sc17202 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17203 => Some(Descriptor {
            name: "CS_17203",
            decode: |bytes| {
                let message = <Cs17203 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17204 => Some(Descriptor {
            name: "SC_17204",
            decode: |bytes| {
                let message = <Sc17204 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17301 => Some(Descriptor {
            name: "CS_17301",
            decode: |bytes| {
                let message = <Cs17301 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        17302 => Some(Descriptor {
            name: "SC_17302",
            decode: |bytes| {
                let message = <Sc17302 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19131 => Some(Descriptor {
            name: "CS_19131",
            decode: |bytes| {
                let message = <Cs19131 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        19132 => Some(Descriptor {
            name: "SC_19132",
            decode: |bytes| {
                let message = <Sc19132 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20205 => Some(Descriptor {
            name: "CS_20205",
            decode: |bytes| {
                let message = <Cs20205 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        20206 => Some(Descriptor {
            name: "SC_20206",
            decode: |bytes| {
                let message = <Sc20206 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26051 => Some(Descriptor {
            name: "CS_26051",
            decode: |bytes| {
                let message = <Cs26051 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26052 => Some(Descriptor {
            name: "SC_26052",
            decode: |bytes| {
                let message = <Sc26052 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26053 => Some(Descriptor {
            name: "CS_26053",
            decode: |bytes| {
                let message = <Cs26053 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26054 => Some(Descriptor {
            name: "SC_26054",
            decode: |bytes| {
                let message = <Sc26054 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26055 => Some(Descriptor {
            name: "CS_26055",
            decode: |bytes| {
                let message = <Cs26055 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26056 => Some(Descriptor {
            name: "SC_26056",
            decode: |bytes| {
                let message = <Sc26056 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26060 => Some(Descriptor {
            name: "CS_26060",
            decode: |bytes| {
                let message = <Cs26060 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26061 => Some(Descriptor {
            name: "SC_26061",
            decode: |bytes| {
                let message = <Sc26061 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26062 => Some(Descriptor {
            name: "CS_26062",
            decode: |bytes| {
                let message = <Cs26062 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26063 => Some(Descriptor {
            name: "SC_26063",
            decode: |bytes| {
                let message = <Sc26063 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26064 => Some(Descriptor {
            name: "CS_26064",
            decode: |bytes| {
                let message = <Cs26064 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26065 => Some(Descriptor {
            name: "SC_26065",
            decode: |bytes| {
                let message = <Sc26065 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26066 => Some(Descriptor {
            name: "CS_26066",
            decode: |bytes| {
                let message = <Cs26066 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26067 => Some(Descriptor {
            name: "SC_26067",
            decode: |bytes| {
                let message = <Sc26067 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26068 => Some(Descriptor {
            name: "CS_26068",
            decode: |bytes| {
                let message = <Cs26068 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26069 => Some(Descriptor {
            name: "SC_26069",
            decode: |bytes| {
                let message = <Sc26069 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26070 => Some(Descriptor {
            name: "CS_26070",
            decode: |bytes| {
                let message = <Cs26070 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26071 => Some(Descriptor {
            name: "SC_26071",
            decode: |bytes| {
                let message = <Sc26071 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26072 => Some(Descriptor {
            name: "CS_26072",
            decode: |bytes| {
                let message = <Cs26072 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26073 => Some(Descriptor {
            name: "SC_26073",
            decode: |bytes| {
                let message = <Sc26073 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26081 => Some(Descriptor {
            name: "CS_26081",
            decode: |bytes| {
                let message = <Cs26081 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26082 => Some(Descriptor {
            name: "SC_26082",
            decode: |bytes| {
                let message = <Sc26082 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26106 => Some(Descriptor {
            name: "CS_26106",
            decode: |bytes| {
                let message = <Cs26106 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        26107 => Some(Descriptor {
            name: "SC_26107",
            decode: |bytes| {
                let message = <Sc26107 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30018 => Some(Descriptor {
            name: "CS_30018",
            decode: |bytes| {
                let message = <Cs30018 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        30019 => Some(Descriptor {
            name: "SC_30019",
            decode: |bytes| {
                let message = <Sc30019 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40001 => Some(Descriptor {
            name: "CS_40001",
            decode: |bytes| {
                let message = <Cs40001 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40002 => Some(Descriptor {
            name: "SC_40002",
            decode: |bytes| {
                let message = <Sc40002 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40003 => Some(Descriptor {
            name: "CS_40003",
            decode: |bytes| {
                let message = <Cs40003 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40004 => Some(Descriptor {
            name: "SC_40004",
            decode: |bytes| {
                let message = <Sc40004 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40007 => Some(Descriptor {
            name: "CS_40007",
            decode: |bytes| {
                let message = <Cs40007 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        40008 => Some(Descriptor {
            name: "SC_40008",
            decode: |bytes| {
                let message = <Sc40008 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60028 => Some(Descriptor {
            name: "CS_60028",
            decode: |bytes| {
                let message = <Cs60028 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60029 => Some(Descriptor {
            name: "SC_60029",
            decode: |bytes| {
                let message = <Sc60029 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60033 => Some(Descriptor {
            name: "CS_60033",
            decode: |bytes| {
                let message = <Cs60033 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60034 => Some(Descriptor {
            name: "SC_60034",
            decode: |bytes| {
                let message = <Sc60034 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60035 => Some(Descriptor {
            name: "CS_60035",
            decode: |bytes| {
                let message = <Cs60035 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        60036 => Some(Descriptor {
            name: "SC_60036",
            decode: |bytes| {
                let message = <Sc60036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12025 => Some(Descriptor {
            name: "CS_12025",
            decode: |bytes| {
                let message = <Cs12025 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12026 => Some(Descriptor {
            name: "SC_12026",
            decode: |bytes| {
                let message = <Sc12026 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12301 => Some(Descriptor {
            name: "CS_12301",
            decode: |bytes| {
                let message = <Cs12301 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        12302 => Some(Descriptor {
            name: "SC_12302",
            decode: |bytes| {
                let message = <Sc12302 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11036 => Some(Descriptor {
            name: "CS_11036",
            decode: |bytes| {
                let message = <Cs11036 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        11037 => Some(Descriptor {
            name: "SC_11037",
            decode: |bytes| {
                let message = <Sc11037 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33411 => Some(Descriptor {
            name: "CS_33411",
            decode: |bytes| {
                let message = <Cs33411 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        33412 => Some(Descriptor {
            name: "SC_33412",
            decode: |bytes| {
                let message = <Sc33412 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        63316 => Some(Descriptor {
            name: "SC_63316",
            decode: |bytes| {
                let message = <Sc63316 as prost::Message>::decode(bytes).ok()?;
                Some(format!("{message:?}"))
            },
        }),
        _ => None,
    }
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcLoad {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub load: u32,
}

impl crate::packet::Required for PtgcLoad {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23094 {
    #[prost(uint32, required, tag = "1")]
    pub game_type: u32,
    #[prost(message, repeated, tag = "2")]
    pub player_list: Vec<PtgcPlayer>,
    #[prost(message, repeated, tag = "3")]
    pub team_list: Vec<PtgcTeam>,
    #[prost(message, repeated, tag = "4")]
    pub load_list: Vec<PtgcLoad>,
    #[prost(uint32, required, tag = "5")]
    pub time: u32,
}

impl crate::packet::Required for Sc23094 {
    const REQUIRED: &'static [u32] = &[1, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23095 {
    #[prost(uint32, required, tag = "1")]
    pub game_type: u32,
    #[prost(message, repeated, tag = "2")]
    pub player_list: Vec<PtgcPlayer>,
    #[prost(message, repeated, tag = "3")]
    pub team_list: Vec<PtgcTeam>,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub ready_list: Vec<u32>,
    #[prost(uint32, required, tag = "5")]
    pub time: u32,
}

impl crate::packet::Required for Sc23095 {
    const REQUIRED: &'static [u32] = &[1, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23101 {
    #[prost(message, repeated, tag = "1")]
    pub player_list: Vec<PtgcCheatBarPlayer>,
    #[prost(uint32, required, tag = "2")]
    pub real_card: u32,
    #[prost(message, repeated, tag = "3")]
    pub card_list: Vec<PtgcCheatBarCard>,
    #[prost(uint32, required, tag = "4")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "5")]
    pub auto_time: u32,
    #[prost(uint32, required, tag = "6")]
    pub start_time: u32,
    #[prost(uint32, required, tag = "7")]
    pub room_type: u32,
}

impl crate::packet::Required for Sc23101 {
    const REQUIRED: &'static [u32] = &[2, 4, 5, 6, 7];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Cs23109 {
    #[prost(uint32, required, tag = "1")]
    pub bot_num: u32,
}

impl crate::packet::Required for Cs23109 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23110 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc23110 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcBidKingPlayerEvent {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub event_id: u32,
}

impl crate::packet::Required for PtgcBidKingPlayerEvent {
    const REQUIRED: &'static [u32] = &[1, 2];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct PtgcBidKingPlayerBid {
    #[prost(uint32, required, tag = "1")]
    pub user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub price: u32,
    #[prost(uint32, required, tag = "3")]
    pub state: u32,
}

impl crate::packet::Required for PtgcBidKingPlayerBid {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23401 {
    #[prost(uint32, optional, tag = "1")]
    pub start_time: Option<u32>,
    #[prost(uint32, required, tag = "2")]
    pub round: u32,
    #[prost(message, required, tag = "3")]
    pub public_event_effect: PtgcBidKingEventEffect,
    #[prost(uint32, repeated, tag = "4", packed = "false")]
    pub event_list: Vec<u32>,
    #[prost(uint32, required, tag = "5")]
    pub timestamp: u32,
}

impl crate::packet::Required for Sc23401 {
    const REQUIRED: &'static [u32] = &[2, 3, 5];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23404 {
    #[prost(uint32, required, tag = "1")]
    pub timestamp: u32,
    #[prost(message, repeated, tag = "2")]
    pub player_events: Vec<PtgcBidKingPlayerEvent>,
    #[prost(message, optional, tag = "3")]
    pub event_effect: Option<PtgcBidKingEventEffect>,
}

impl crate::packet::Required for Sc23404 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23407 {
    #[prost(uint32, required, tag = "1")]
    pub timestamp: u32,
    #[prost(message, repeated, tag = "2")]
    pub bid_list: Vec<PtgcBidKingPlayerBid>,
}

impl crate::packet::Required for Sc23407 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23408 {
    #[prost(uint32, required, tag = "1")]
    pub bid_user_id: u32,
    #[prost(uint32, required, tag = "2")]
    pub bid_price: u32,
    #[prost(message, repeated, tag = "3")]
    pub item_list: Vec<PtgcBidKingItem>,
    #[prost(int32, required, tag = "4")]
    pub change_gold: i32,
}

impl crate::packet::Required for Sc23408 {
    const REQUIRED: &'static [u32] = &[1, 2, 4];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc23412 {
    #[prost(uint32, required, tag = "1")]
    pub round: u32,
    #[prost(uint32, required, tag = "2")]
    pub opt_type: u32,
    #[prost(uint32, required, tag = "3")]
    pub user_id: u32,
}

impl crate::packet::Required for Sc23412 {
    const REQUIRED: &'static [u32] = &[1, 2, 3];
}
