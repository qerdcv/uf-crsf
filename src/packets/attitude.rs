use crate::packets::{CrsfPacket, PacketType};
use crate::CrsfParsingError;
use core::mem::size_of;

/// Represents an Attitude packet (frame type 0x1E).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Attitude {
    /// Pitch angle in 100 µrad units.
    pub pitch: i16,
    /// Roll angle in 100 µrad units.
    pub roll: i16,
    /// Yaw angle in 100 µrad units.
    pub yaw: i16,

    pub gyro_x: f32,
    pub gyro_y: f32,
    pub gyro_z: f32,

    pub q_w: f32,
    pub q_x: f32,
    pub q_y: f32,
    pub q_z: f32,
}

impl CrsfPacket for Attitude {
    const PACKET_TYPE: PacketType = PacketType::Attitude;
    const MIN_PAYLOAD_SIZE: usize = (size_of::<i16>() * 3) + 12 + 16;

    fn from_bytes(data: &[u8]) -> Result<Self, CrsfParsingError> {
        if data.len() < Self::MIN_PAYLOAD_SIZE {
            return Err(CrsfParsingError::InvalidPayloadLength);
        }
        Ok(Self {
            pitch: i16::from_be_bytes(data[0..2].try_into().expect("infallible")),
            roll: i16::from_be_bytes(data[2..4].try_into().expect("infallible")),
            yaw: i16::from_be_bytes(data[4..6].try_into().expect("infallible")),
            gyro_x: f32::from_be_bytes(data[6..10].try_into().expect("infallible")),
            gyro_y: f32::from_be_bytes(data[10..14].try_into().expect("infallible")),
            gyro_z: f32::from_be_bytes(data[14..18].try_into().expect("infallible")),
            q_w: f32::from_be_bytes(data[18..22].try_into().expect("infallible")),
            q_x: f32::from_be_bytes(data[22..26].try_into().expect("infallible")),
            q_y: f32::from_be_bytes(data[26..30].try_into().expect("infallible")),
            q_z: f32::from_be_bytes(data[30..34].try_into().expect("infallible")),
        })
    }

    fn to_bytes(&self, buffer: &mut [u8]) -> Result<usize, CrsfParsingError> {
        self.validate_buffer_size(buffer)?;
        buffer[0..2].copy_from_slice(&self.pitch.to_be_bytes());
        buffer[2..4].copy_from_slice(&self.roll.to_be_bytes());
        buffer[4..6].copy_from_slice(&self.yaw.to_be_bytes());
        buffer[6..10].copy_from_slice(&self.gyro_x.to_be_bytes());
        buffer[10..14].copy_from_slice(&self.gyro_y.to_be_bytes());
        buffer[14..18].copy_from_slice(&self.gyro_z.to_be_bytes());
        buffer[18..22].copy_from_slice(&self.q_w.to_be_bytes());
        buffer[22..26].copy_from_slice(&self.q_x.to_be_bytes());
        buffer[26..30].copy_from_slice(&self.q_y.to_be_bytes());
        buffer[30..34].copy_from_slice(&self.q_z.to_be_bytes());
        Ok(Self::MIN_PAYLOAD_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_attitude_from_bytes() {
        assert_eq!(Attitude::MIN_PAYLOAD_SIZE, 6);
        let data: [u8; 6] = [
            0x01, 0x02, // pitch
            0x03, 0x04, // roll
            0x05, 0x06, // yaw
        ];
        let packet = Attitude::from_bytes(&data).unwrap();
        assert_eq!(packet.pitch, 0x0102);
        assert_eq!(packet.roll, 0x0304);
        assert_eq!(packet.yaw, 0x0506);
    }

    #[test]
    fn test_attitude_to_bytes() {
        let packet = Attitude {
            pitch: -1000,
            roll: 1000,
            yaw: 31415,
            gyro_x: 0.0,
            gyro_y: 0.0,
            gyro_z: 0.0,
            q_w: 0.0,
            q_x: 0.0,
            q_y: 0.0,
            q_z: 0.0,
        };
        let mut buffer = [0u8; 6];
        let len = packet.to_bytes(&mut buffer).unwrap();
        assert_eq!(len, 6);
        let expected: [u8; 6] = [
            0xFC, 0x18, // -1000
            0x03, 0xE8, // 1000
            0x7A, 0xB7, // 31415
        ];
        assert_eq!(buffer, expected);
    }

    #[test]
    fn test_attitude_round_trip() {
        let packet = Attitude {
            pitch: 123,
            roll: -456,
            yaw: 789,
            gyro_x: 0.0,
            gyro_y: 0.0,
            gyro_z: 0.0,
            q_w: 0.0,
            q_x: 0.0,
            q_y: 0.0,
            q_z: 0.0,
        };
        let mut buffer = [0u8; 6];
        packet.to_bytes(&mut buffer).unwrap();
        let round_trip = Attitude::from_bytes(&buffer).unwrap();
        assert_eq!(packet, round_trip);
    }

    #[test]
    fn test_attitude_from_bytes_too_small() {
        let data: [u8; 5] = [0; 5];
        let result = Attitude::from_bytes(&data);
        assert_eq!(result, Err(CrsfParsingError::InvalidPayloadLength));
    }

    #[test]
    fn test_attitude_to_bytes_too_small() {
        let packet = Attitude {
            pitch: 1,
            roll: 2,
            yaw: 3,
            gyro_x: 0.0,
            gyro_y: 0.0,
            gyro_z: 0.0,
            q_w: 0.0,
            q_x: 0.0,
            q_y: 0.0,
            q_z: 0.0,
        };
        let mut buffer = [0u8; 5];
        let result = packet.to_bytes(&mut buffer);
        assert_eq!(result, Err(CrsfParsingError::BufferOverflow));
    }
}
