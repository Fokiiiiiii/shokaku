use shokaku::bootstrap::relay::Relay;
use std::{
    env,
    error::Error,
    io::{self, ErrorKind},
    net::{SocketAddr, TcpListener},
};

pub(super) struct BoundNetwork {
    pub(super) listeners: Vec<TcpListener>,
    pub(super) bound_addresses: Vec<SocketAddr>,
    pub(super) advertised: SocketAddr,
    pub(super) relay_advertise: SocketAddr,
    pub(super) relay: Option<Relay>,
}

impl BoundNetwork {
    pub(super) fn bind(addresses: &[SocketAddr]) -> Result<Self, Box<dyn Error>> {
        let listeners: Vec<_> = addresses
            .iter()
            .map(TcpListener::bind)
            .collect::<io::Result<_>>()?;
        let bound_addresses: Vec<SocketAddr> = listeners
            .iter()
            .map(TcpListener::local_addr)
            .collect::<io::Result<_>>()?;
        let advertised = advertised_address(bound_addresses[0])?;
        let relay_advertise = relay_advertised_address(bound_addresses[0], advertised)?;
        let relay = relay(relay_advertise)?;
        Ok(Self {
            listeners,
            bound_addresses,
            advertised,
            relay_advertise,
            relay,
        })
    }
}

fn advertised_address(first_bound_address: SocketAddr) -> Result<SocketAddr, Box<dyn Error>> {
    let advertised = match env::var("SHOKAKU_ADVERTISE") {
        Ok(value) => value
            .parse::<SocketAddr>()
            .map_err(|_| io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_ADVERTISE"))?,
        Err(env::VarError::NotPresent) => first_bound_address,
        Err(_) => {
            return Err(
                io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_ADVERTISE").into(),
            );
        }
    };
    if advertised.ip().is_unspecified() || advertised.port() == 0 {
        return Err(
            io::Error::new(ErrorKind::InvalidInput, "an advertised address is required").into(),
        );
    }
    Ok(advertised)
}

fn relay_advertised_address(
    first_bound_address: SocketAddr,
    advertised: SocketAddr,
) -> Result<SocketAddr, Box<dyn Error>> {
    let relay_advertise = match env::var("SHOKAKU_GATEWAY_RELAY_ADVERTISE") {
        Ok(value) => value.parse::<SocketAddr>().map_err(|_| {
            io::Error::new(
                ErrorKind::InvalidInput,
                "invalid SHOKAKU_GATEWAY_RELAY_ADVERTISE",
            )
        })?,
        Err(env::VarError::NotPresent) => {
            if first_bound_address.ip().is_unspecified() {
                advertised
            } else {
                first_bound_address
            }
        }
        Err(_) => {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "invalid SHOKAKU_GATEWAY_RELAY_ADVERTISE",
            )
            .into());
        }
    };
    if relay_advertise.ip().is_unspecified() || relay_advertise.port() == 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "invalid SHOKAKU_GATEWAY_RELAY_ADVERTISE",
        )
        .into());
    }
    Ok(relay_advertise)
}

fn relay(relay_advertise: SocketAddr) -> Result<Option<Relay>, Box<dyn Error>> {
    let relay = match env::var("SHOKAKU_GATEWAY_RELAY") {
        Ok(upstream) => {
            let (host, port) = upstream.rsplit_once(':').ok_or_else(|| {
                io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_GATEWAY_RELAY")
            })?;
            if host.is_empty()
                || host.contains(char::is_whitespace)
                || port.parse::<u16>().ok().filter(|p| *p != 0).is_none()
                || (host.contains(':') && !(host.starts_with('[') && host.ends_with(']')))
            {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    "invalid SHOKAKU_GATEWAY_RELAY",
                )
                .into());
            }
            Some(Relay::new(upstream, relay_advertise))
        }
        Err(env::VarError::NotPresent) => None,
        Err(_) => {
            return Err(
                io::Error::new(ErrorKind::InvalidInput, "invalid SHOKAKU_GATEWAY_RELAY").into(),
            );
        }
    };
    Ok(relay)
}
