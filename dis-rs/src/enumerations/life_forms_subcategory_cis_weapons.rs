use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Life Forms-Subcategory-C.I.S. Weapons [UID 17] (SISO-REF-010 uid 17)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LifeFormsSubcategoryCISWeapons {
    #[default]
    Automatic = 201,
    Psm545Mm = 202,
    SelfLoading = 203,
    Tt33762MmTokarev = 204,
    AssaultRifleAkAndAkm762Mm = 205,
    AssaultRifleAk74AndAks74545Mm = 206,
    SelfLoadingRifle = 207,
    SniperRifleSvd762MmDragunov = 208,
    Aksu74545Mm = 209,
    Pps43762Mm = 210,
    PpSh41762Mm = 211,
    GeneralPurposePk762Mm = 212,
    HeavyDShK38AndModel3846127MmDegtyarev = 213,
    HeavyNsv127Mm = 214,
    LightRpd762Mm = 215,
    LightRpk762Mm = 216,
    LightRpk74545Mm = 217,
    HandGrenadeM75 = 218,
    HandGrenadeRgd5 = 219,
    ApHandGrenadeF1 = 220,
    AtHandGrenadeRkg3 = 221,
    AtHandGrenadeRkg3m = 222,
    AtHandGrenadeRkg3t = 223,
    FragmentationHandGrenadeRgn = 224,
    FragmentationHandGrenadeRgo = 225,
    SmokeHandGrenadeRdg1 = 226,
    PlamyaLauncher30MmAgs17 = 227,
    RifleMountedLauncherBg1540Mm = 228,
    Lpo50 = 229,
    Roks3 = 230,
    CartMountedTpo50 = 231,
    GimletSa16 = 232,
    GrailSa7 = 233,
    GremlinSa14 = 234,
    SaggerAt3 = 235,
    SaxhornAt7 = 236,
    SpigotABAt14 = 237,
    Sa18 = 238,
    Sa19 = 239,
    Grad1pManportableTripodRocketLauncher122Mm = 240,
    LightAntiArmorWeaponRpg18 = 241,
    LightAntiTankWeaponRpg22 = 242,
    MgAndRpg = 243,
    PortableRocketLauncherRpg16 = 244,
    RecoillessGun73MmSpg9 = 245,
    VatRocketLauncherRpg7 = 246,
    Mon50AntiPersonnelMine = 248,
    Rpg29Vampir = 249,
    LaserDesignator = 250,
    At4Spigot = 251,
    Sa24IglaS = 252,
    Type69Rpg = 253,
}

impl LifeFormsSubcategoryCISWeapons {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            201 => Some(Self::Automatic),
            202 => Some(Self::Psm545Mm),
            203 => Some(Self::SelfLoading),
            204 => Some(Self::Tt33762MmTokarev),
            205 => Some(Self::AssaultRifleAkAndAkm762Mm),
            206 => Some(Self::AssaultRifleAk74AndAks74545Mm),
            207 => Some(Self::SelfLoadingRifle),
            208 => Some(Self::SniperRifleSvd762MmDragunov),
            209 => Some(Self::Aksu74545Mm),
            210 => Some(Self::Pps43762Mm),
            211 => Some(Self::PpSh41762Mm),
            212 => Some(Self::GeneralPurposePk762Mm),
            213 => Some(Self::HeavyDShK38AndModel3846127MmDegtyarev),
            214 => Some(Self::HeavyNsv127Mm),
            215 => Some(Self::LightRpd762Mm),
            216 => Some(Self::LightRpk762Mm),
            217 => Some(Self::LightRpk74545Mm),
            218 => Some(Self::HandGrenadeM75),
            219 => Some(Self::HandGrenadeRgd5),
            220 => Some(Self::ApHandGrenadeF1),
            221 => Some(Self::AtHandGrenadeRkg3),
            222 => Some(Self::AtHandGrenadeRkg3m),
            223 => Some(Self::AtHandGrenadeRkg3t),
            224 => Some(Self::FragmentationHandGrenadeRgn),
            225 => Some(Self::FragmentationHandGrenadeRgo),
            226 => Some(Self::SmokeHandGrenadeRdg1),
            227 => Some(Self::PlamyaLauncher30MmAgs17),
            228 => Some(Self::RifleMountedLauncherBg1540Mm),
            229 => Some(Self::Lpo50),
            230 => Some(Self::Roks3),
            231 => Some(Self::CartMountedTpo50),
            232 => Some(Self::GimletSa16),
            233 => Some(Self::GrailSa7),
            234 => Some(Self::GremlinSa14),
            235 => Some(Self::SaggerAt3),
            236 => Some(Self::SaxhornAt7),
            237 => Some(Self::SpigotABAt14),
            238 => Some(Self::Sa18),
            239 => Some(Self::Sa19),
            240 => Some(Self::Grad1pManportableTripodRocketLauncher122Mm),
            241 => Some(Self::LightAntiArmorWeaponRpg18),
            242 => Some(Self::LightAntiTankWeaponRpg22),
            243 => Some(Self::MgAndRpg),
            244 => Some(Self::PortableRocketLauncherRpg16),
            245 => Some(Self::RecoillessGun73MmSpg9),
            246 => Some(Self::VatRocketLauncherRpg7),
            248 => Some(Self::Mon50AntiPersonnelMine),
            249 => Some(Self::Rpg29Vampir),
            250 => Some(Self::LaserDesignator),
            251 => Some(Self::At4Spigot),
            252 => Some(Self::Sa24IglaS),
            253 => Some(Self::Type69Rpg),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic (APS) 9-mm, Stechkin",
            Self::Psm545Mm => "PSM 5.45-mm",
            Self::SelfLoading => "Self-loading (PM) 9-mm, Makarov",
            Self::Tt33762MmTokarev => "TT-33 7.62-mm, Tokarev",
            Self::AssaultRifleAkAndAkm762Mm => "Assault rifle AK and AKM, 7.62-mm",
            Self::AssaultRifleAk74AndAks74545Mm => "Assault rifle AK-74 and AKS-74, 5.45-mm",
            Self::SelfLoadingRifle => "Self-loading rifle (SKS), 7.62-mm, Simonov",
            Self::SniperRifleSvd762MmDragunov => "Sniper rifle SVD 7.62-mm, Dragunov",
            Self::Aksu74545Mm => "AKSU-74 5.45-mm",
            Self::Pps43762Mm => "PPS-43 7.62-mm",
            Self::PpSh41762Mm => "PPSh-41 7.62-mm",
            Self::GeneralPurposePk762Mm => "General purpose PK 7.62-mm",
            Self::HeavyDShK38AndModel3846127MmDegtyarev => "Heavy DShK-38 and Model 38/46 12.7-mm, Degtyarev",
            Self::HeavyNsv127Mm => "Heavy NSV 12.7-mm",
            Self::LightRpd762Mm => "Light RPD 7.62-mm",
            Self::LightRpk762Mm => "Light RPK 7.62-mm",
            Self::LightRpk74545Mm => "Light RPK-74 5.45-mm",
            Self::HandGrenadeM75 => "Hand grenade M75",
            Self::HandGrenadeRgd5 => "Hand grenade RGD-5",
            Self::ApHandGrenadeF1 => "AP hand grenade F1",
            Self::AtHandGrenadeRkg3 => "AT hand grenade RKG-3",
            Self::AtHandGrenadeRkg3m => "AT hand grenade RKG-3M",
            Self::AtHandGrenadeRkg3t => "AT hand grenade RKG-3T",
            Self::FragmentationHandGrenadeRgn => "Fragmentation hand grenade RGN",
            Self::FragmentationHandGrenadeRgo => "Fragmentation hand grenade RGO",
            Self::SmokeHandGrenadeRdg1 => "Smoke hand grenade RDG-1",
            Self::PlamyaLauncher30MmAgs17 => "Plamya launcher, 30-mm AGS-17",
            Self::RifleMountedLauncherBg1540Mm => "Rifle-mounted launcher, BG-15 40-mm",
            Self::Lpo50 => "LPO-50",
            Self::Roks3 => "ROKS-3",
            Self::CartMountedTpo50 => "Cart-mounted TPO-50",
            Self::GimletSa16 => "Gimlet SA-16",
            Self::GrailSa7 => "Grail SA-7",
            Self::GremlinSa14 => "Gremlin SA-14",
            Self::SaggerAt3 => "Sagger AT-3 (MCLOS)",
            Self::SaxhornAt7 => "Saxhorn AT-7",
            Self::SpigotABAt14 => "Spigot A/B AT-14",
            Self::Sa18 => "SA-18",
            Self::Sa19 => "SA-19",
            Self::Grad1pManportableTripodRocketLauncher122Mm => "Grad-1P manportable tripod rocket launcher, 122-mm (for Spesnatz and other specialists; aka 9P132)",
            Self::LightAntiArmorWeaponRpg18 => "Light Anti-Armor weapon RPG-18",
            Self::LightAntiTankWeaponRpg22 => "Light Anti-Tank weapon RPG-22",
            Self::MgAndRpg => "MG & RPG",
            Self::PortableRocketLauncherRpg16 => "Portable rocket launcher RPG-16",
            Self::RecoillessGun73MmSpg9 => "Recoilless gun 73-mm SPG-9",
            Self::VatRocketLauncherRpg7 => "VAT rocket launcher RPG-7",
            Self::Mon50AntiPersonnelMine => "Mon-50 Anti-Personnel mine",
            Self::Rpg29Vampir => "RPG-29 Vampir",
            Self::LaserDesignator => "Laser Designator",
            Self::At4Spigot => "AT-4 Spigot",
            Self::Sa24IglaS => "SA-24 Igla-S",
            Self::Type69Rpg => "Type 69 RPG",
        }
    }
}


impl Marshal for LifeFormsSubcategoryCISWeapons {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for LifeFormsSubcategoryCISWeapons {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Automatic))
    }
}

impl PduSize for LifeFormsSubcategoryCISWeapons {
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
        let original = LifeFormsSubcategoryCISWeapons::Automatic;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [201]);
        let decoded = LifeFormsSubcategoryCISWeapons::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = LifeFormsSubcategoryCISWeapons::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, LifeFormsSubcategoryCISWeapons::Automatic);
    }
}
