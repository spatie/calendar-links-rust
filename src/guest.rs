use crate::Error;

/// A guest invited to an event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Guest {
    email: String,
    optional: bool,
}

impl Guest {
    pub(crate) fn new(email: String, optional: bool) -> Result<Self, Error> {
        if !valid_email(&email) {
            return Err(Error::InvalidGuestEmail(email));
        }
        Ok(Self { email, optional })
    }

    /// The address, in its original spelling.
    pub fn email(&self) -> &str {
        &self.email
    }

    /// Whether attendance is optional.
    pub fn is_optional(&self) -> bool {
        self.optional
    }
}

fn valid_email(email: &str) -> bool {
    email.is_ascii()
        && email.len() <= 254
        && email.rsplit_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && local.len() <= 64
                && !local.starts_with('.')
                && !local.ends_with('.')
                && !local.contains("..")
                && local
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".!#$%&'*+-/=?^_`{|}~".contains(&b))
                && valid_domain(domain)
        })
}

fn valid_domain(domain: &str) -> bool {
    if let Some(address) = domain.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        return address
            .split_once(':')
            .filter(|(prefix, _)| prefix.eq_ignore_ascii_case("IPv6"))
            .map_or_else(
                || address.parse::<std::net::Ipv4Addr>().is_ok(),
                |(_, address)| address.parse::<std::net::Ipv6Addr>().is_ok(),
            );
    }

    domain.contains('.')
        && domain.rsplit('.').next().is_some_and(|label| {
            label
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
        })
        && domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}
