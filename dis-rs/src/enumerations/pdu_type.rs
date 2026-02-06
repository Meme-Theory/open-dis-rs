use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// DIS-PDU Type [UID 4] (SISO-REF-010 uid 4)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PduType {
    #[default]
    Other = 0,
    EntityState = 1,
    Fire = 2,
    Detonation = 3,
    Collision = 4,
    ServiceRequest = 5,
    ResupplyOffer = 6,
    ResupplyReceived = 7,
    ResupplyCancel = 8,
    RepairComplete = 9,
    RepairResponse = 10,
    CreateEntity = 11,
    RemoveEntity = 12,
    StartResume = 13,
    StopFreeze = 14,
    Acknowledge = 15,
    ActionRequest = 16,
    ActionResponse = 17,
    DataQuery = 18,
    SetData = 19,
    Data = 20,
    EventReport = 21,
    Comment = 22,
    ElectromagneticEmission = 23,
    Laser = 24,
    Transmitter = 25,
    Signal = 26,
    Receiver = 27,
    Iff = 28,
    Acoustic = 29,
    SupplementalEmissionEntityState = 30,
    IntercomSignal = 31,
    CommunicationsNode = 32,
    AggregateState = 33,
    IsGroupOf = 34,
    TransferOwnership = 35,
    IsPartOf = 36,
    MinefieldState = 37,
    MinefieldQuery = 38,
    MinefieldData = 39,
    MinefieldResponseNack = 40,
    EnvironmentalProcess = 41,
    GriddedData = 42,
    PointObjectState = 43,
    LinearObjectState = 44,
    ArealObjectState = 45,
    Tspi = 46,
    Appearance = 47,
    ArticulatedParts = 48,
    LeFire = 49,
    LeDetonation = 50,
    CreateEntityR = 51,
    RemoveEntityR = 52,
    StartResumeR = 53,
    StopFreezeR = 54,
    AcknowledgeR = 55,
    ActionRequestR = 56,
    ActionResponseR = 57,
    DataQueryR = 58,
    SetDataR = 59,
    DataR = 60,
    EventReportR = 61,
    CommentR = 62,
    RecordR = 63,
    SetRecordR = 64,
    RecordQueryR = 65,
    CollisionElastic = 66,
    EntityStateUpdate = 67,
    DirectedEnergyFire = 68,
    EntityDamageStatus = 69,
    InformationOperationsAction = 70,
    InformationOperationsReport = 71,
    Attribute = 72,
    ApplicationControl = 73,
    IffInteractive = 74,
    LogicalObjectState = 75,
    LogicalNetworkState = 76,
    Weather = 77,
}

impl PduType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Other),
            1 => Some(Self::EntityState),
            2 => Some(Self::Fire),
            3 => Some(Self::Detonation),
            4 => Some(Self::Collision),
            5 => Some(Self::ServiceRequest),
            6 => Some(Self::ResupplyOffer),
            7 => Some(Self::ResupplyReceived),
            8 => Some(Self::ResupplyCancel),
            9 => Some(Self::RepairComplete),
            10 => Some(Self::RepairResponse),
            11 => Some(Self::CreateEntity),
            12 => Some(Self::RemoveEntity),
            13 => Some(Self::StartResume),
            14 => Some(Self::StopFreeze),
            15 => Some(Self::Acknowledge),
            16 => Some(Self::ActionRequest),
            17 => Some(Self::ActionResponse),
            18 => Some(Self::DataQuery),
            19 => Some(Self::SetData),
            20 => Some(Self::Data),
            21 => Some(Self::EventReport),
            22 => Some(Self::Comment),
            23 => Some(Self::ElectromagneticEmission),
            24 => Some(Self::Laser),
            25 => Some(Self::Transmitter),
            26 => Some(Self::Signal),
            27 => Some(Self::Receiver),
            28 => Some(Self::Iff),
            29 => Some(Self::Acoustic),
            30 => Some(Self::SupplementalEmissionEntityState),
            31 => Some(Self::IntercomSignal),
            32 => Some(Self::CommunicationsNode),
            33 => Some(Self::AggregateState),
            34 => Some(Self::IsGroupOf),
            35 => Some(Self::TransferOwnership),
            36 => Some(Self::IsPartOf),
            37 => Some(Self::MinefieldState),
            38 => Some(Self::MinefieldQuery),
            39 => Some(Self::MinefieldData),
            40 => Some(Self::MinefieldResponseNack),
            41 => Some(Self::EnvironmentalProcess),
            42 => Some(Self::GriddedData),
            43 => Some(Self::PointObjectState),
            44 => Some(Self::LinearObjectState),
            45 => Some(Self::ArealObjectState),
            46 => Some(Self::Tspi),
            47 => Some(Self::Appearance),
            48 => Some(Self::ArticulatedParts),
            49 => Some(Self::LeFire),
            50 => Some(Self::LeDetonation),
            51 => Some(Self::CreateEntityR),
            52 => Some(Self::RemoveEntityR),
            53 => Some(Self::StartResumeR),
            54 => Some(Self::StopFreezeR),
            55 => Some(Self::AcknowledgeR),
            56 => Some(Self::ActionRequestR),
            57 => Some(Self::ActionResponseR),
            58 => Some(Self::DataQueryR),
            59 => Some(Self::SetDataR),
            60 => Some(Self::DataR),
            61 => Some(Self::EventReportR),
            62 => Some(Self::CommentR),
            63 => Some(Self::RecordR),
            64 => Some(Self::SetRecordR),
            65 => Some(Self::RecordQueryR),
            66 => Some(Self::CollisionElastic),
            67 => Some(Self::EntityStateUpdate),
            68 => Some(Self::DirectedEnergyFire),
            69 => Some(Self::EntityDamageStatus),
            70 => Some(Self::InformationOperationsAction),
            71 => Some(Self::InformationOperationsReport),
            72 => Some(Self::Attribute),
            73 => Some(Self::ApplicationControl),
            74 => Some(Self::IffInteractive),
            75 => Some(Self::LogicalObjectState),
            76 => Some(Self::LogicalNetworkState),
            77 => Some(Self::Weather),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Other => "Other",
            Self::EntityState => "Entity State",
            Self::Fire => "Fire",
            Self::Detonation => "Detonation",
            Self::Collision => "Collision",
            Self::ServiceRequest => "Service Request",
            Self::ResupplyOffer => "Resupply Offer",
            Self::ResupplyReceived => "Resupply Received",
            Self::ResupplyCancel => "Resupply Cancel",
            Self::RepairComplete => "Repair Complete",
            Self::RepairResponse => "Repair Response",
            Self::CreateEntity => "Create Entity",
            Self::RemoveEntity => "Remove Entity",
            Self::StartResume => "Start/Resume",
            Self::StopFreeze => "Stop/Freeze",
            Self::Acknowledge => "Acknowledge",
            Self::ActionRequest => "Action Request",
            Self::ActionResponse => "Action Response",
            Self::DataQuery => "Data Query",
            Self::SetData => "Set Data",
            Self::Data => "Data",
            Self::EventReport => "Event Report",
            Self::Comment => "Comment",
            Self::ElectromagneticEmission => "Electromagnetic Emission",
            Self::Laser => "Laser",
            Self::Transmitter => "Transmitter",
            Self::Signal => "Signal",
            Self::Receiver => "Receiver",
            Self::Iff => "IFF",
            Self::Acoustic => "Acoustic",
            Self::SupplementalEmissionEntityState => "Supplemental Emission / Entity State",
            Self::IntercomSignal => "Intercom Signal",
            Self::CommunicationsNode => "Communications Node",
            Self::AggregateState => "Aggregate State",
            Self::IsGroupOf => "IsGroupOf",
            Self::TransferOwnership => "Transfer Ownership",
            Self::IsPartOf => "IsPartOf",
            Self::MinefieldState => "Minefield State",
            Self::MinefieldQuery => "Minefield Query",
            Self::MinefieldData => "Minefield Data",
            Self::MinefieldResponseNack => "Minefield Response NACK",
            Self::EnvironmentalProcess => "Environmental Process",
            Self::GriddedData => "Gridded Data",
            Self::PointObjectState => "Point Object State",
            Self::LinearObjectState => "Linear Object State",
            Self::ArealObjectState => "Areal Object State",
            Self::Tspi => "TSPI",
            Self::Appearance => "Appearance",
            Self::ArticulatedParts => "Articulated Parts",
            Self::LeFire => "LE Fire",
            Self::LeDetonation => "LE Detonation",
            Self::CreateEntityR => "Create Entity-R",
            Self::RemoveEntityR => "Remove Entity-R",
            Self::StartResumeR => "Start/Resume-R",
            Self::StopFreezeR => "Stop/Freeze-R",
            Self::AcknowledgeR => "Acknowledge-R",
            Self::ActionRequestR => "Action Request-R",
            Self::ActionResponseR => "Action Response-R",
            Self::DataQueryR => "Data Query-R",
            Self::SetDataR => "Set Data-R",
            Self::DataR => "Data-R",
            Self::EventReportR => "Event Report-R",
            Self::CommentR => "Comment-R",
            Self::RecordR => "Record-R",
            Self::SetRecordR => "Set Record-R",
            Self::RecordQueryR => "Record Query-R",
            Self::CollisionElastic => "Collision-Elastic",
            Self::EntityStateUpdate => "Entity State Update",
            Self::DirectedEnergyFire => "Directed Energy Fire",
            Self::EntityDamageStatus => "Entity Damage Status",
            Self::InformationOperationsAction => "Information Operations Action",
            Self::InformationOperationsReport => "Information Operations Report",
            Self::Attribute => "Attribute",
            Self::ApplicationControl => "Application Control",
            Self::IffInteractive => "IFF Interactive",
            Self::LogicalObjectState => "Logical Object State",
            Self::LogicalNetworkState => "Logical Network State",
            Self::Weather => "Weather",
        }
    }
}


impl Marshal for PduType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for PduType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::Other))
    }
}

impl PduSize for PduType {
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
        let original = PduType::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [0]);
        let decoded = PduType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = PduType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, PduType::Other);
    }
}
