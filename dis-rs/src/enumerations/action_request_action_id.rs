use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Action Request-Action ID [UID 71] (SISO-REF-010 uid 71)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActionRequestActionId(pub u16);

#[allow(non_upper_case_globals)]
impl ActionRequestActionId {
    pub const Other: Self = Self(0);
    pub const LocalStorageOfTheRequestedInformation: Self = Self(1);
    pub const InformSmOfEventRanOutOfAmmunition: Self = Self(2);
    pub const InformSmOfEventKilledInAction: Self = Self(3);
    pub const InformSmOfEventDamage: Self = Self(4);
    pub const InformSmOfEventMobilityDisabled: Self = Self(5);
    pub const InformSmOfEventFireDisabled: Self = Self(6);
    pub const InformSmOfEventRanOutOfFuel: Self = Self(7);
    pub const RecallCheckpointData: Self = Self(8);
    pub const RecallInitialParameters: Self = Self(9);
    pub const InitiateTetherLead: Self = Self(10);
    pub const InitiateTetherFollow: Self = Self(11);
    pub const Untether: Self = Self(12);
    pub const InitiateServiceStationResupply: Self = Self(13);
    pub const InitiateTailgateResupply: Self = Self(14);
    pub const InitiateHitchLead: Self = Self(15);
    pub const InitiateHitchFollow: Self = Self(16);
    pub const Unhitch: Self = Self(17);
    pub const Mount: Self = Self(18);
    pub const Dismount: Self = Self(19);
    pub const StartDrc: Self = Self(20);
    pub const StopDrc: Self = Self(21);
    pub const DataQuery: Self = Self(22);
    pub const StatusRequest: Self = Self(23);
    pub const SendObjectStateData: Self = Self(24);
    pub const Reconstitute: Self = Self(25);
    pub const LockSiteConfiguration: Self = Self(26);
    pub const UnlockSiteConfiguration: Self = Self(27);
    pub const UpdateSiteConfiguration: Self = Self(28);
    pub const QuerySiteConfiguration: Self = Self(29);
    pub const TetheringInformation: Self = Self(30);
    pub const MountIntent: Self = Self(31);
    pub const AcceptSubscription: Self = Self(33);
    pub const Unsubscribe: Self = Self(34);
    pub const TeleportEntity: Self = Self(35);
    pub const ChangeAggregateState: Self = Self(36);
    pub const RequestStartPdu: Self = Self(37);
    pub const WakeupGetReadyForInitialization: Self = Self(38);
    pub const InitializeInternalParameters: Self = Self(39);
    pub const SendPlanData: Self = Self(40);
    pub const SynchronizeInternalClocks: Self = Self(41);
    pub const Run: Self = Self(42);
    pub const SaveInternalParameters: Self = Self(43);
    pub const SimulateMalfunction: Self = Self(44);
    pub const JoinExercise: Self = Self(45);
    pub const ResignExercise: Self = Self(46);
    pub const TimeAdvance: Self = Self(47);
    pub const TaccsfLosRequestType1: Self = Self(100);
    pub const TaccsfLosRequestType2: Self = Self(101);
    pub const AirmountMountRequest: Self = Self(4303);
    pub const AirmountDismountRequest: Self = Self(4304);
    pub const AirmountInformationRequest: Self = Self(4305);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "Other",
            1 => "Local storage of the requested information",
            2 => "Inform SM of event \"ran out of ammunition\"",
            3 => "Inform SM of event \"killed in action\"",
            4 => "Inform SM of event \"damage\"",
            5 => "Inform SM of event \"mobility disabled\"",
            6 => "Inform SM of event \"fire disabled\"",
            7 => "Inform SM of event \"ran out of fuel\"",
            8 => "Recall checkpoint data",
            9 => "Recall initial parameters",
            10 => "Initiate tether-lead",
            11 => "Initiate tether-follow",
            12 => "Untether",
            13 => "Initiate service station resupply",
            14 => "Initiate tailgate resupply",
            15 => "Initiate hitch lead",
            16 => "Initiate hitch follow",
            17 => "Unhitch",
            18 => "Mount",
            19 => "Dismount",
            20 => "Start DRC (Daily Readiness Check)",
            21 => "Stop DRC",
            22 => "Data Query",
            23 => "Status Request",
            24 => "Send Object State Data",
            25 => "Reconstitute",
            26 => "Lock Site Configuration",
            27 => "Unlock Site Configuration",
            28 => "Update Site Configuration",
            29 => "Query Site Configuration",
            30 => "Tethering Information",
            31 => "Mount Intent",
            33 => "Accept Subscription",
            34 => "Unsubscribe",
            35 => "Teleport entity",
            36 => "Change aggregate state",
            37 => "Request Start PDU",
            38 => "Wakeup get ready for initialization",
            39 => "Initialize internal parameters",
            40 => "Send plan data",
            41 => "Synchronize internal clocks",
            42 => "Run",
            43 => "Save internal parameters",
            44 => "Simulate malfunction",
            45 => "Join exercise",
            46 => "Resign exercise",
            47 => "Time advance",
            100 => "TACCSF LOS Request-Type 1",
            101 => "TACCSF LOS Request-Type 2",
            4303 => "Airmount Mount Request",
            4304 => "Airmount Dismount Request",
            4305 => "Airmount Information Request",
            _ => "Unknown",
        }
    }
}

impl Marshal for ActionRequestActionId {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for ActionRequestActionId {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for ActionRequestActionId {
    fn marshalled_size(&self) -> usize {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip() {
        let original = ActionRequestActionId::Other;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = ActionRequestActionId::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = ActionRequestActionId(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = ActionRequestActionId::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
