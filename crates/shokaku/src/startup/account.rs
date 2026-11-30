use shokaku::{
    login::{LocalAccount, Region, SdkAccount, snapshot::Snapshot},
    player::gamedata::GameData,
};
use std::{
    env,
    error::Error,
    ffi::OsString,
    io::{self, ErrorKind},
    net::SocketAddr,
    num::NonZeroU32,
};

pub(super) struct Accounts {
    pub(super) local: Option<LocalAccount>,
    pub(super) sdk: Option<SdkAccount>,
    pub(super) registration_id: Option<NonZeroU32>,
    pub(super) state_path: Option<OsString>,
    pub(super) account_id: Option<u32>,
}

impl Accounts {
    pub(super) fn load(addresses: &[SocketAddr]) -> Result<Self, Box<dyn Error>> {
        let account = local_account()?;
        let sdk_account = sdk_account()?;
        let registration_id = match env::var("SHOKAKU_LOCAL_REGISTER_ID") {
            Ok(value) => Some(value.parse::<NonZeroU32>().map_err(|_| {
                io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_LOCAL_REGISTER_ID")
            })?),
            Err(env::VarError::NotPresent) => None,
            Err(error) => return Err(error.into()),
        };
        let state_path = env::var_os("SHOKAKU_PLAYER_STATE");
        if registration_id.is_some()
            && (account.is_some()
                || sdk_account.is_some()
                || env::var_os("SHOKAKU_LOGIN_SNAPSHOT").is_some()
                || state_path.is_none()
                || addresses.iter().any(|address| !address.ip().is_loopback()))
        {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "local registration requires a loopback listener and player state without other accounts or a snapshot",
            )
            .into());
        }
        if account.is_some() && sdk_account.is_some() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "local and SDK accounts cannot be configured together",
            )
            .into());
        }
        let account_id = account
            .as_ref()
            .map(LocalAccount::id)
            .or_else(|| sdk_account.as_ref().map(SdkAccount::id))
            .or(registration_id.map(NonZeroU32::get));
        if account.is_some() && addresses.iter().any(|address| !address.ip().is_loopback()) {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "local authentication requires a loopback listener",
            )
            .into());
        }
        Ok(Self {
            local: account,
            sdk: sdk_account,
            registration_id,
            state_path,
            account_id,
        })
    }

    pub(super) fn load_snapshot(
        &self,
        region: Region,
        gamedata: Option<&GameData>,
        gm: bool,
    ) -> Result<Option<Snapshot>, Box<dyn Error>> {
        let Self {
            local: account,
            sdk: sdk_account,
            registration_id,
            state_path,
            account_id,
        } = self;
        let mut snapshot = env::var_os("SHOKAKU_LOGIN_SNAPSHOT")
            .map(|path| {
                let account_id = account_id.ok_or_else(|| {
                    io::Error::new(ErrorKind::InvalidInput, "snapshot requires a local account")
                })?;
                Snapshot::load(path, region, account_id)
            })
            .transpose()?;
        if let Some(snapshot) = &mut snapshot {
            snapshot.set_gm(gm);
        }
        if account.is_some() && snapshot.is_none() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "configured account requires SHOKAKU_LOGIN_SNAPSHOT for login synchronization",
            )
            .into());
        }
        if snapshot.is_none()
            && (sdk_account.is_some() || registration_id.is_some())
            && !shokaku::login::new_account::creation_sync_ready(
                region,
                account_id.unwrap(),
                gamedata,
            )
        {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "new account login synchronization cannot be projected",
            )
            .into());
        }
        if sdk_account.is_some() && snapshot.is_none() && state_path.is_none() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "new SDK account requires SHOKAKU_PLAYER_STATE",
            )
            .into());
        }
        if snapshot.is_some() && state_path.is_none() {
            if env::var_os("SHOKAKU_ALLOW_STATELESS").is_none_or(|v| v != "1") {
                return Err(io::Error::new(ErrorKind::InvalidInput, "login snapshot requires SHOKAKU_PLAYER_STATE (or SHOKAKU_ALLOW_STATELESS=1 for development)").into());
            }
            eprintln!("warning: state-dependent features are disabled");
        }
        Ok(snapshot)
    }
}

fn local_account() -> io::Result<Option<LocalAccount>> {
    let fields = [
        "SHOKAKU_LOCAL_ACCOUNT",
        "SHOKAKU_LOCAL_PASSWORD_HASH",
        "SHOKAKU_LOCAL_ACCOUNT_ID",
    ];
    if fields.iter().all(|name| env::var_os(name).is_none()) {
        return Ok(None);
    }
    let invalid = || io::Error::new(ErrorKind::InvalidInput, "invalid local account settings");
    let [name, hash, id] = fields.map(env::var);
    let id = id
        .ok()
        .and_then(|value| value.parse().ok())
        .ok_or_else(invalid)?;
    LocalAccount::new(
        name.map_err(|_| invalid())?,
        hash.map_err(|_| invalid())?,
        id,
    )
    .map(Some)
    .ok_or_else(invalid)
}

fn sdk_account() -> io::Result<Option<SdkAccount>> {
    let value = match env::var("SHOKAKU_SDK_ACCOUNT") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => return Ok(None),
        Err(_) => {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "SHOKAKU_SDK_ACCOUNT must be UTF-8",
            ));
        }
    };
    let invalid = || io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_SDK_ACCOUNT");
    let mut parts = value.split(':');
    let channel = parts.next().ok_or_else(invalid)?;
    let uid = parts.next().ok_or_else(invalid)?;
    let id = parts
        .next()
        .filter(|_| parts.next().is_none())
        .filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|value| value.parse::<u32>().ok())
        .and_then(std::num::NonZeroU32::new)
        .ok_or_else(invalid)?;
    SdkAccount::new(channel.to_owned(), uid.to_owned(), id)
        .map(Some)
        .ok_or_else(invalid)
}
