use crate::{
    connection::{ConstantRequestDataLen, EncodeIpmiCommand, IpmiCommand, NetFn, NotEnoughData},
    storage::Timestamp,
};

pub struct GetRepositoryInfo;

impl ConstantRequestDataLen for GetRepositoryInfo {
    const REQUEST_DATA_LEN: usize = 0;
}

impl EncodeIpmiCommand for GetRepositoryInfo {
    const NETFN: NetFn = NetFn::Storage;
    const CMD: u8 = 0x20;

    fn request_data_len(&self) -> usize {
        Self::REQUEST_DATA_LEN
    }

    fn write_request_data(&self, data: &mut [u8]) {
        debug_assert!(data.is_empty());
    }
}

impl IpmiCommand for GetRepositoryInfo {
    type Output = RepositoryInfo;

    type Error = NotEnoughData;

    fn parse_success_response(data: &[u8]) -> Result<Self::Output, Self::Error> {
        RepositoryInfo::parse(data).ok_or(NotEnoughData)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FreeSpace {
    Full,
    AtLeast { bytes: u16 },
    Unspecified,
}

impl From<u16> for FreeSpace {
    fn from(value: u16) -> Self {
        match value {
            0x0000 => Self::Full,
            0xFFFF => Self::Unspecified,
            v => Self::AtLeast { bytes: v },
        }
    }
}

impl core::fmt::Display for FreeSpace {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            FreeSpace::Full => write!(f, "Full"),
            FreeSpace::AtLeast { bytes } => write!(f, "At least {} bytes", bytes),
            FreeSpace::Unspecified => write!(f, "Unspecified"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operation {
    ModalityUnspecified,
    NonModalUpdate,
    ModalUpdate,
    NonModalAndModalUpdate,
    Delete,
    PartialAdd,
    Reserve,
    GetAllocInfo,
}

#[derive(Clone, Debug)]
pub struct RepositoryInfo {
    pub version_major: u8,
    pub version_minor: u8,
    pub record_count: u16,
    pub free_space: FreeSpace,
    pub most_recent_addition: Timestamp,
    pub most_recent_erase: Timestamp,
    pub overflow: bool,
    pub supported_ops: heapless::Vec<Operation, 5>,
}

impl RepositoryInfo {
    pub fn parse(v: &[u8]) -> Option<Self> {
        if v.len() < 14 {
            return None;
        }

        let version_minor = (v[0] & 0xF0) >> 4;
        let version_major = v[0] & 0x0F;
        let record_count = u16::from_le_bytes([v[1], v[2]]);
        let free_space = FreeSpace::from(u16::from_le_bytes([v[3], v[4]]));
        let most_recent_addition = Timestamp::from(u32::from_le_bytes([v[5], v[6], v[7], v[8]]));
        let most_recent_erase = Timestamp::from(u32::from_le_bytes([v[9], v[10], v[11], v[12]]));
        let overflow = (v[13] & 0x80) == 0x80;

        let modality = (v[13] & 0x60) >> 5;
        let modality = match modality {
            0b00 => Operation::ModalityUnspecified,
            0b01 => Operation::NonModalUpdate,
            0b10 => Operation::ModalUpdate,
            0b11 => Operation::NonModalAndModalUpdate,
            _ => unreachable!(),
        };

        let mut ops = heapless::Vec::new();
        let _ = ops.push(modality);

        for (offset, command) in [
            Operation::GetAllocInfo,
            Operation::Reserve,
            Operation::PartialAdd,
            Operation::Delete,
        ]
        .into_iter()
        .enumerate()
        {
            if v[13] & (1 << offset) == (1 << offset) {
                let _ = ops.push(command);
            }
        }

        Some(Self {
            version_major,
            version_minor,
            record_count,
            free_space,
            most_recent_addition,
            most_recent_erase,
            overflow,
            supported_ops: ops,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_rejects_short_response() {
        for len in 0..14 {
            let data = [0u8; 14];
            assert!(RepositoryInfo::parse(&data[..len]).is_none());
        }
    }

    #[test]
    fn parse_decodes_update_modality_independently_of_command_bits() {
        let cases = [
            (0b00, Operation::ModalityUnspecified),
            (0b01, Operation::NonModalUpdate),
            (0b10, Operation::ModalUpdate),
            (0b11, Operation::NonModalAndModalUpdate),
        ];

        for (bits, expected_modality) in cases {
            let mut data = [0u8; 14];
            data[13] = (bits << 5) | 0x03;
            let info = RepositoryInfo::parse(&data).unwrap();
            assert_eq!(info.supported_ops[0], expected_modality);
            assert!(info.supported_ops.contains(&Operation::GetAllocInfo));
            assert!(info.supported_ops.contains(&Operation::Reserve));
        }
    }
}
