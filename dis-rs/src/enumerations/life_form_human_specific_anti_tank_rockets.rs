use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Form-Human-Specific-Anti Tank Rockets [UID 518] (SISO-REF-010 uid 518)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormHumanSpecificAntiTankRockets {
    #[default]
    Other = 0,
    _82mmB300 = 10,
    _82mmShipon = 11,
    _83mmMk153Mod0Smaw = 12,
    _66mmM72Law = 20,
    _66mmM72a1Law = 21,
    _66mmM72a2Law = 22,
    _66mmM72a3Law = 23,
    _66mmM72a4Law = 24,
    _66mmM72a5Law = 25,
    _66mmM72a6Law = 26,
    _66mmM72a7Law = 27,
    _66mmM72e8Law = 28,
    _66mmM72e9Law = 29,
    _66mmM72e10Law = 30,
    _66mmM72asLaw = 31,
    _94mmLaw80 = 35,
    _60mmM1Bazooka = 40,
    _60mmM1a1Bazooka = 41,
    _60mmM9Bazooka = 42,
    _60mmM9a1Bazooka = 43,
    _89mmM20SuperBazooka = 44,
    _89mmM20a1SuperBazooka = 45,
    _89mmM20b1SuperBazooka = 46,
    _89mmM20a1b1SuperBazooka = 47,
    _89mmM25ThreeShotBazooka = 48,
    _89mmInstalazaM65 = 49,
    _90mmInstalazaC90 = 50,
    _90mmC90Cr = 51,
    _90mmC90CrAm = 52,
    _90mmC90CrBk = 53,
    _90mmC90CrIn = 54,
    _60mmPzF3 = 60,
    _60mmPzF3It = 61,
    _60mmPzF3Bunkerfaust = 62,
    _44mmPzF44 = 65,
    _30mmPanzerfaust30 = 70,
    _50mmPanzerfaust60 = 71,
    _60mmPanzerfaust100 = 72,
    _60mmPanzerfaust150 = 73,
    _88mmPanzerschreckRPzB = 75,
    _83mmRl83Blindicide = 80,
    _100mmRl100Blindicide = 81,
    _90mmM79Osa = 85,
    _64mmM80Zolja = 86,
    _67mmArmburstCrossbow = 90,
    _40mmType69Rpg = 93,
    _89mmPiat = 95,
    _40mmRpg2 = 100,
    _64mmRpg18Mukha = 101,
    _725mmRpg22Netto = 102,
    _725mmRpg26Aglen = 103,
    _105mmRpg29Vampir = 104,
    _105mmRpg30Kryuk = 105,
    _105mmRpg32Nashshab = 106,
    _105mmRpg27Tavolga = 107,
    _125mmRpg28Klyukva = 108,
    _40mmRpg7 = 110,
    _40mmPsrl1 = 111,
    _40mmGs777Psrl2 = 112,
    _40mmRpg7v2 = 113,
    _40mmRpg7d3 = 114,
    _68mmRpg76Komar = 120,
    _120mmSepDard120 = 125,
    _58mmWasp58 = 128,
    _73mmLrac7350 = 130,
    _89mmLrac89F1Strim = 131,
    _90mmMatador = 135,
    _90mmMatadorMp = 136,
    _90mmMatadorWb = 137,
    _90mmMatadorAs = 138,
    _78mmMaraAntiTankRocketLauncher = 140,
    _120mmType98Pf98 = 145,
}

impl LifeFormHumanSpecificAntiTankRockets {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            10 => Some(Self::_82mmB300),
            11 => Some(Self::_82mmShipon),
            12 => Some(Self::_83mmMk153Mod0Smaw),
            20 => Some(Self::_66mmM72Law),
            21 => Some(Self::_66mmM72a1Law),
            22 => Some(Self::_66mmM72a2Law),
            23 => Some(Self::_66mmM72a3Law),
            24 => Some(Self::_66mmM72a4Law),
            25 => Some(Self::_66mmM72a5Law),
            26 => Some(Self::_66mmM72a6Law),
            27 => Some(Self::_66mmM72a7Law),
            28 => Some(Self::_66mmM72e8Law),
            29 => Some(Self::_66mmM72e9Law),
            30 => Some(Self::_66mmM72e10Law),
            31 => Some(Self::_66mmM72asLaw),
            35 => Some(Self::_94mmLaw80),
            40 => Some(Self::_60mmM1Bazooka),
            41 => Some(Self::_60mmM1a1Bazooka),
            42 => Some(Self::_60mmM9Bazooka),
            43 => Some(Self::_60mmM9a1Bazooka),
            44 => Some(Self::_89mmM20SuperBazooka),
            45 => Some(Self::_89mmM20a1SuperBazooka),
            46 => Some(Self::_89mmM20b1SuperBazooka),
            47 => Some(Self::_89mmM20a1b1SuperBazooka),
            48 => Some(Self::_89mmM25ThreeShotBazooka),
            49 => Some(Self::_89mmInstalazaM65),
            50 => Some(Self::_90mmInstalazaC90),
            51 => Some(Self::_90mmC90Cr),
            52 => Some(Self::_90mmC90CrAm),
            53 => Some(Self::_90mmC90CrBk),
            54 => Some(Self::_90mmC90CrIn),
            60 => Some(Self::_60mmPzF3),
            61 => Some(Self::_60mmPzF3It),
            62 => Some(Self::_60mmPzF3Bunkerfaust),
            65 => Some(Self::_44mmPzF44),
            70 => Some(Self::_30mmPanzerfaust30),
            71 => Some(Self::_50mmPanzerfaust60),
            72 => Some(Self::_60mmPanzerfaust100),
            73 => Some(Self::_60mmPanzerfaust150),
            75 => Some(Self::_88mmPanzerschreckRPzB),
            80 => Some(Self::_83mmRl83Blindicide),
            81 => Some(Self::_100mmRl100Blindicide),
            85 => Some(Self::_90mmM79Osa),
            86 => Some(Self::_64mmM80Zolja),
            90 => Some(Self::_67mmArmburstCrossbow),
            93 => Some(Self::_40mmType69Rpg),
            95 => Some(Self::_89mmPiat),
            100 => Some(Self::_40mmRpg2),
            101 => Some(Self::_64mmRpg18Mukha),
            102 => Some(Self::_725mmRpg22Netto),
            103 => Some(Self::_725mmRpg26Aglen),
            104 => Some(Self::_105mmRpg29Vampir),
            105 => Some(Self::_105mmRpg30Kryuk),
            106 => Some(Self::_105mmRpg32Nashshab),
            107 => Some(Self::_105mmRpg27Tavolga),
            108 => Some(Self::_125mmRpg28Klyukva),
            110 => Some(Self::_40mmRpg7),
            111 => Some(Self::_40mmPsrl1),
            112 => Some(Self::_40mmGs777Psrl2),
            113 => Some(Self::_40mmRpg7v2),
            114 => Some(Self::_40mmRpg7d3),
            120 => Some(Self::_68mmRpg76Komar),
            125 => Some(Self::_120mmSepDard120),
            128 => Some(Self::_58mmWasp58),
            130 => Some(Self::_73mmLrac7350),
            131 => Some(Self::_89mmLrac89F1Strim),
            135 => Some(Self::_90mmMatador),
            136 => Some(Self::_90mmMatadorMp),
            137 => Some(Self::_90mmMatadorWb),
            138 => Some(Self::_90mmMatadorAs),
            140 => Some(Self::_78mmMaraAntiTankRocketLauncher),
            145 => Some(Self::_120mmType98Pf98),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::_82mmB300 => "82mm B-300",
            Self::_82mmShipon => "82mm Shipon",
            Self::_83mmMk153Mod0Smaw => "83mm MK153 Mod 0 SMAW",
            Self::_66mmM72Law => "66mm M72 LAW",
            Self::_66mmM72a1Law => "66mm M72A1 LAW",
            Self::_66mmM72a2Law => "66mm M72A2 LAW",
            Self::_66mmM72a3Law => "66mm M72A3 LAW",
            Self::_66mmM72a4Law => "66mm M72A4 LAW",
            Self::_66mmM72a5Law => "66mm M72A5 LAW",
            Self::_66mmM72a6Law => "66mm M72A6 LAW",
            Self::_66mmM72a7Law => "66mm M72A7 LAW",
            Self::_66mmM72e8Law => "66mm M72E8 LAW",
            Self::_66mmM72e9Law => "66mm M72E9 LAW",
            Self::_66mmM72e10Law => "66mm M72E10 LAW",
            Self::_66mmM72asLaw => "66mm M72AS LAW",
            Self::_94mmLaw80 => "94mm LAW 80",
            Self::_60mmM1Bazooka => "60mm M1 Bazooka",
            Self::_60mmM1a1Bazooka => "60mm M1A1 Bazooka",
            Self::_60mmM9Bazooka => "60mm M9 Bazooka",
            Self::_60mmM9a1Bazooka => "60mm M9A1 Bazooka",
            Self::_89mmM20SuperBazooka => "89mm M20 Super Bazooka",
            Self::_89mmM20a1SuperBazooka => "89mm M20A1 Super Bazooka",
            Self::_89mmM20b1SuperBazooka => "89mm M20B1 Super Bazooka",
            Self::_89mmM20a1b1SuperBazooka => "89mm M20A1B1 Super Bazooka",
            Self::_89mmM25ThreeShotBazooka => "89mm M25 Three Shot Bazooka",
            Self::_89mmInstalazaM65 => "89mm Instalaza M65",
            Self::_90mmInstalazaC90 => "90mm Instalaza C90",
            Self::_90mmC90Cr => "90mm C90-CR (M3)",
            Self::_90mmC90CrAm => "90mm C90-CR-AM (M3)",
            Self::_90mmC90CrBk => "90mm C90-CR-BK (M3)",
            Self::_90mmC90CrIn => "90mm C90-CR-IN (M3)",
            Self::_60mmPzF3 => "60mm PzF 3",
            Self::_60mmPzF3It => "60mm PzF 3-IT",
            Self::_60mmPzF3Bunkerfaust => "60mm PzF 3 Bunkerfaust",
            Self::_44mmPzF44 => "44mm PzF 44",
            Self::_30mmPanzerfaust30 => "30mm Panzerfaust 30",
            Self::_50mmPanzerfaust60 => "50mm Panzerfaust 60",
            Self::_60mmPanzerfaust100 => "60mm Panzerfaust 100",
            Self::_60mmPanzerfaust150 => "60mm Panzerfaust 150",
            Self::_88mmPanzerschreckRPzB => "88mm Panzerschreck RPzB",
            Self::_83mmRl83Blindicide => "83mm RL-83 Blindicide",
            Self::_100mmRl100Blindicide => "100mm RL-100 Blindicide",
            Self::_90mmM79Osa => "90mm M79 Osa (Wasp)",
            Self::_64mmM80Zolja => "64mm M80 Zolja (Wasp)",
            Self::_67mmArmburstCrossbow => "67mm Armburst Crossbow",
            Self::_40mmType69Rpg => "40mm Type-69 RPG",
            Self::_89mmPiat => "89mm PIAT",
            Self::_40mmRpg2 => "40mm RPG-2",
            Self::_64mmRpg18Mukha => "64mm RPG-18 Mukha",
            Self::_725mmRpg22Netto => "72.5mm RPG-22 Netto",
            Self::_725mmRpg26Aglen => "72.5mm RPG-26 Aglen",
            Self::_105mmRpg29Vampir => "105mm RPG-29 Vampir",
            Self::_105mmRpg30Kryuk => "105mm RPG-30 Kryuk",
            Self::_105mmRpg32Nashshab => "105mm RPG-32 Nashshab",
            Self::_105mmRpg27Tavolga => "105mm RPG-27 Tavolga",
            Self::_125mmRpg28Klyukva => "125mm RPG-28 Klyukva",
            Self::_40mmRpg7 => "40mm RPG-7",
            Self::_40mmPsrl1 => "40mm PSRL-1 (RPG-7USA)",
            Self::_40mmGs777Psrl2 => "40mm GS-777/PSRL-2",
            Self::_40mmRpg7v2 => "40mm RPG-7V2",
            Self::_40mmRpg7d3 => "40mm RPG-7D3",
            Self::_68mmRpg76Komar => "68mm RPG-76 Komar (Mosquito)",
            Self::_120mmSepDard120 => "120mm SEP Dard 120",
            Self::_58mmWasp58 => "58mm WASP 58",
            Self::_73mmLrac7350 => "73mm LRAC 73-50",
            Self::_89mmLrac89F1Strim => "89mm LRAC 89-F1 STRIM",
            Self::_90mmMatador => "90mm MATADOR (Man-Portable Anti-Tank, Anti-DOoR)",
            Self::_90mmMatadorMp => "90mm MATADOR-MP",
            Self::_90mmMatadorWb => "90mm MATADOR-WB",
            Self::_90mmMatadorAs => "90mm MATADOR-AS",
            Self::_78mmMaraAntiTankRocketLauncher => "78mm MARA Anti-Tank Rocket Launcher",
            Self::_120mmType98Pf98 => "120mm Type-98 PF98",
        }
    }
}


impl Marshal for LifeFormHumanSpecificAntiTankRockets {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormHumanSpecificAntiTankRockets {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for LifeFormHumanSpecificAntiTankRockets {
    fn marshalled_size(&self) -> usize {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = LifeFormHumanSpecificAntiTankRockets::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = LifeFormHumanSpecificAntiTankRockets::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormHumanSpecificAntiTankRockets::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormHumanSpecificAntiTankRockets::Other);
    }
}
