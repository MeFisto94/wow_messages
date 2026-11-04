use std::io::{Read, Write};

use crate::wrath::{
    CooldownSpell, InitialSpell,
};

/// Auto generated from the original `wowm` in file [`wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm:54`](https://github.com/gtker/wow_messages/tree/main/wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm#L54):
/// ```text
/// smsg SMSG_INITIAL_SPELLS = 0x012A {
///     u8 unknown1;
///     u16 spell_count;
///     InitialSpell[spell_count] initial_spells;
///     u16 cooldown_count;
///     CooldownSpell[-] cooldowns;
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SMSG_INITIAL_SPELLS {
    /// cmangos/mangoszero: sets to 0
    pub unknown1: u8,
    pub initial_spells: Vec<InitialSpell>,
    /// azerothcore counts the cooldowns it leaves out of the packet as well, so the list is read to the end of the packet rather than by this.
    pub cooldown_count: u16,
    pub cooldowns: Vec<CooldownSpell>,
}

impl crate::private::Sealed for SMSG_INITIAL_SPELLS {}
impl SMSG_INITIAL_SPELLS {
    fn read_inner(mut r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseErrorKind> {
        if !(5..=458756).contains(&body_size) {
            return Err(crate::errors::ParseErrorKind::InvalidSize);
        }

        // unknown1: u8
        let unknown1 = crate::util::read_u8_le(&mut r)?;

        // spell_count: u16
        let spell_count = crate::util::read_u16_le(&mut r)?;

        // initial_spells: InitialSpell[spell_count]
        let initial_spells = {
            let mut initial_spells = Vec::with_capacity(spell_count as usize);
            for _ in 0..spell_count {
                initial_spells.push(InitialSpell::read(&mut r)?);
            }
            initial_spells
        };

        // cooldown_count: u16
        let cooldown_count = crate::util::read_u16_le(&mut r)?;

        // cooldowns: CooldownSpell[-]
        let cooldowns = {
            let mut current_size = {
                1 // unknown1: u8
                + 2 // spell_count: u16
                + initial_spells.len() * 6 // initial_spells: InitialSpell[spell_count]
                + 2 // cooldown_count: u16
            };
            let mut cooldowns = Vec::with_capacity(body_size as usize - current_size);
            while current_size < (body_size as usize) {
                cooldowns.push(CooldownSpell::read(&mut r)?);
                current_size += 16;
            }
            cooldowns
        };

        Ok(Self {
            unknown1,
            initial_spells,
            cooldown_count,
            cooldowns,
        })
    }

}

impl crate::Message for SMSG_INITIAL_SPELLS {
    const OPCODE: u32 = 0x012a;

    #[cfg(feature = "print-testcase")]
    fn message_name(&self) -> &'static str {
        "SMSG_INITIAL_SPELLS"
    }

    fn size_without_header(&self) -> u32 {
        self.size() as u32
    }

    fn write_into_vec(&self, mut w: impl Write) -> Result<(), std::io::Error> {
        // unknown1: u8
        w.write_all(&self.unknown1.to_le_bytes())?;

        // spell_count: u16
        w.write_all(&(self.initial_spells.len() as u16).to_le_bytes())?;

        // initial_spells: InitialSpell[spell_count]
        for i in self.initial_spells.iter() {
            i.write_into_vec(&mut w)?;
        }

        // cooldown_count: u16
        w.write_all(&self.cooldown_count.to_le_bytes())?;

        // cooldowns: CooldownSpell[-]
        for i in self.cooldowns.iter() {
            i.write_into_vec(&mut w)?;
        }

        Ok(())
    }

    fn read_body<S: crate::private::Sealed>(r: &mut &[u8], body_size: u32) -> Result<Self, crate::errors::ParseError> {
        Self::read_inner(r, body_size).map_err(|a| crate::errors::ParseError::new(298, "SMSG_INITIAL_SPELLS", body_size, a))
    }

}

#[cfg(feature = "wrath")]
impl crate::wrath::ServerMessage for SMSG_INITIAL_SPELLS {}

impl SMSG_INITIAL_SPELLS {
    pub(crate) fn size(&self) -> usize {
        1 // unknown1: u8
        + 2 // spell_count: u16
        + self.initial_spells.len() * 6 // initial_spells: InitialSpell[spell_count]
        + 2 // cooldown_count: u16
        + self.cooldowns.len() * 16 // cooldowns: CooldownSpell[-]
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::missing_const_for_fn)]
    use super::SMSG_INITIAL_SPELLS;
    use super::*;
    use super::super::*;
    use crate::wrath::opcodes::ServerOpcodeMessage;
    use crate::wrath::{ClientMessage, ServerMessage};

    const HEADER_SIZE: usize = 2 + 2;
    const RAW0: [u8; 15] = [ 0x00, 0x0D, 0x2A, 0x01, 0x00, 0x01, 0x00, 0x85, 0x00,
         0x00, 0x00, 0x00, 0x00, 0x01, 0x00, ];

    pub(crate) fn expected0() -> SMSG_INITIAL_SPELLS {
        SMSG_INITIAL_SPELLS {
            unknown1: 0x0,
            initial_spells: vec![
                InitialSpell {
                    spell_id: 0x85,
                    unknown1: 0x0,
                },
            ],
            cooldown_count: 0x1,
            cooldowns: vec![ ],
        }

    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm` line 406.
    #[cfg(feature = "sync")]
    #[cfg_attr(feature = "sync", test)]
    fn smsg_initial_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::read_unencrypted(&mut std::io::Cursor::new(&RAW0)).unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIAL_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIAL_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm` line 406.
    #[cfg(feature = "tokio")]
    #[cfg_attr(feature = "tokio", tokio::test)]
    async fn tokio_smsg_initial_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::tokio_read_unencrypted(&mut std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIAL_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIAL_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.tokio_write_unencrypted_server(&mut std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

    // Generated from `wow_message_parser/wowm/world/spell/smsg_initial_spells.wowm` line 406.
    #[cfg(feature = "async-std")]
    #[cfg_attr(feature = "async-std", async_std::test)]
    async fn astd_smsg_initial_spells0() {
        let expected = expected0();
        let t = ServerOpcodeMessage::astd_read_unencrypted(&mut async_std::io::Cursor::new(&RAW0)).await.unwrap();
        let t = match t {
            ServerOpcodeMessage::SMSG_INITIAL_SPELLS(t) => t,
            opcode => panic!("incorrect opcode. Expected SMSG_INITIAL_SPELLS, got {opcode:#?}"),
        };

        assert_eq!(t.as_ref(), &expected);
        assert_eq!(t.size() + HEADER_SIZE, RAW0.len());

        let mut dest = Vec::with_capacity(RAW0.len());
        expected.astd_write_unencrypted_server(&mut async_std::io::Cursor::new(&mut dest)).await.unwrap();

        assert_eq!(dest, RAW0);
    }

}

