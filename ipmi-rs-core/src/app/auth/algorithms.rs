#![allow(missing_docs)]

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AuthenticationAlgorithm {
    RakpNone,
    RakpHmacSha1,
    RakpHmacMd5,
    RakpHmacSha256,
}

impl AuthenticationAlgorithm {
    /// Parse an authentication algorithm from its wire byte.
    pub const fn from_value(value: u8) -> Option<Self> {
        match value {
            0x00 => Some(Self::RakpNone),
            0x01 => Some(Self::RakpHmacSha1),
            0x02 => Some(Self::RakpHmacMd5),
            0x03 => Some(Self::RakpHmacSha256),
            _ => None,
        }
    }

    /// Return the wire byte for this authentication algorithm.
    pub const fn value(&self) -> u8 {
        match self {
            Self::RakpNone => 0x00,
            Self::RakpHmacSha1 => 0x01,
            Self::RakpHmacMd5 => 0x02,
            Self::RakpHmacSha256 => 0x03,
        }
    }
}

impl From<AuthenticationAlgorithm> for u8 {
    fn from(value: AuthenticationAlgorithm) -> Self {
        value.value()
    }
}

impl TryFrom<u8> for AuthenticationAlgorithm {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_value(value).ok_or(())
    }
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConfidentialityAlgorithm {
    None,
    AesCbc128,
    Xrc4_128,
    Xrc4_40,
}

impl ConfidentialityAlgorithm {
    /// Parse a confidentiality algorithm from its wire byte.
    pub const fn from_value(value: u8) -> Option<Self> {
        match value {
            0x00 => Some(Self::None),
            0x01 => Some(Self::AesCbc128),
            0x02 => Some(Self::Xrc4_128),
            0x03 => Some(Self::Xrc4_40),
            _ => None,
        }
    }

    /// Return the wire byte for this confidentiality algorithm.
    pub const fn value(&self) -> u8 {
        match self {
            Self::None => 0x00,
            Self::AesCbc128 => 0x01,
            Self::Xrc4_128 => 0x02,
            Self::Xrc4_40 => 0x03,
        }
    }
}

impl TryFrom<u8> for ConfidentialityAlgorithm {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_value(value).ok_or(())
    }
}

impl From<ConfidentialityAlgorithm> for u8 {
    fn from(value: ConfidentialityAlgorithm) -> Self {
        value.value()
    }
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IntegrityAlgorithm {
    None,
    HmacSha1_96,
    HmacMd5_128,
    Md5_128,
    HmacSha256_128,
}

impl IntegrityAlgorithm {
    /// Parse an integrity algorithm from its wire byte.
    pub const fn from_value(value: u8) -> Option<Self> {
        match value {
            0x00 => Some(Self::None),
            0x01 => Some(Self::HmacSha1_96),
            0x02 => Some(Self::HmacMd5_128),
            0x03 => Some(Self::Md5_128),
            0x04 => Some(Self::HmacSha256_128),
            _ => None,
        }
    }

    /// Return the wire byte for this integrity algorithm.
    pub const fn value(&self) -> u8 {
        match self {
            Self::None => 0x00,
            Self::HmacSha1_96 => 0x01,
            Self::HmacMd5_128 => 0x02,
            Self::Md5_128 => 0x03,
            Self::HmacSha256_128 => 0x04,
        }
    }
}

impl TryFrom<u8> for IntegrityAlgorithm {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_value(value).ok_or(())
    }
}

impl From<IntegrityAlgorithm> for u8 {
    fn from(value: IntegrityAlgorithm) -> Self {
        value.value()
    }
}
