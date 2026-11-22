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
pub struct Cs11800 {
    #[prost(uint32, required, tag = "1")]
    pub r#type: u32,
}

impl crate::packet::Required for Cs11800 {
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
pub struct Cs12212 {
    #[prost(uint32, repeated, tag = "1", packed = "false")]
    pub ship_id_list: Vec<u32>,
}

impl crate::packet::Required for Cs12212 {
    const REQUIRED: &'static [u32] = &[];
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
pub struct Cs18104 {
    #[prost(uint32, required, tag = "1")]
    pub id: u32,
}

impl crate::packet::Required for Cs18104 {
    const REQUIRED: &'static [u32] = &[1];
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
pub struct Keyvaluelist {
    #[prost(uint32, required, tag = "1")]
    pub key: u32,
    #[prost(message, repeated, tag = "2")]
    pub value_list: Vec<Keyvalue>,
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
pub struct NavalacademyClass {
    #[prost(uint32, required, tag = "1")]
    pub proficiency: u32,
}

impl crate::packet::Required for NavalacademyClass {
    const REQUIRED: &'static [u32] = &[1];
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
}

impl crate::packet::Required for Sc11003 {
    const REQUIRED: &'static [u32] = &[
        1, 2, 3, 4, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 24, 26, 27, 30,
        35, 36, 37, 41, 43, 46, 47, 48, 50, 52, 53,
    ];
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
pub struct Sc11015 {
    #[prost(message, repeated, tag = "1")]
    pub buff_list: Vec<Benefitbuff>,
}

impl crate::packet::Required for Sc11015 {
    const REQUIRED: &'static [u32] = &[];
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
pub struct Sc11300 {
    #[prost(message, repeated, tag = "1")]
    pub notice_list: Vec<Noticeinfo>,
}

impl crate::packet::Required for Sc11300 {
    const REQUIRED: &'static [u32] = &[];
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
pub struct Sc12010 {
    #[prost(message, repeated, tag = "1")]
    pub ship_list: Vec<Shipinfo>,
}

impl crate::packet::Required for Sc12010 {
    const REQUIRED: &'static [u32] = &[];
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
pub struct Sc12031 {
    #[prost(uint32, required, tag = "1")]
    pub energy_auto_increase_time: u32,
}

impl crate::packet::Required for Sc12031 {
    const REQUIRED: &'static [u32] = &[1];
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
pub struct Sc12041 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc12041 {
    const REQUIRED: &'static [u32] = &[1];
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Sc12101 {
    #[prost(message, repeated, tag = "1")]
    pub group_list: Vec<Groupinfo>,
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
pub struct Sc12213 {
    #[prost(message, repeated, tag = "1")]
    pub ship_count_list: Vec<Kvdata>,
}

impl crate::packet::Required for Sc12213 {
    const REQUIRED: &'static [u32] = &[];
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
pub struct Sc14101 {
    #[prost(message, repeated, tag = "1")]
    pub equip_skin_list: Vec<Equipskininfo>,
}

impl crate::packet::Required for Sc14101 {
    const REQUIRED: &'static [u32] = &[];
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
pub struct Sc17108 {
    #[prost(uint32, required, tag = "1")]
    pub result: u32,
}

impl crate::packet::Required for Sc17108 {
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
pub struct Sc18105 {
    #[prost(message, required, tag = "1")]
    pub info: Targetinfo,
}

impl crate::packet::Required for Sc18105 {
    const REQUIRED: &'static [u32] = &[1];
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
pub struct Sc20001 {
    #[prost(message, repeated, tag = "1")]
    pub info: Vec<Taskinfo>,
}

impl crate::packet::Required for Sc20001 {
    const REQUIRED: &'static [u32] = &[];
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
pub struct Sc60000 {
    #[prost(message, required, tag = "1")]
    pub guild: GuildInfo,
}

impl crate::packet::Required for Sc60000 {
    const REQUIRED: &'static [u32] = &[1];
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
        11752 => Some(Descriptor {
            name: "SC_11752",
            decode: |bytes| {
                let message = <Sc11752 as prost::Message>::decode(bytes).ok()?;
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
        _ => None,
    }
}
