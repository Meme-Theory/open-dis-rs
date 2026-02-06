use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Cyber Recon Type [UID 694] (SISO-REF-010 uid 694)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CyberReconType {
    #[default]
    AccountDiscovery = 1,
    AdMalware = 2,
    AntivirusTrojan = 3,
    ApplicationWindowDiscovery = 4,
    ArpScan = 5,
    BannerGrabbing = 6,
    BounceScan = 7,
    BrowserBookmarkDiscovery = 8,
    CloudInfrastructureDiscovery = 9,
    CloudServiceDashboard = 10,
    CloudServiceDiscovery = 11,
    Compliance = 12,
    Csrf = 13,
    DatabaseInjection = 14,
    DatabaseStructure = 15,
    DbManufactureVersion = 16,
    Device = 17,
    Dns = 18,
    Domain = 19,
    DomainTrustDiscovery = 20,
    FileAndDirectoryDiscovery = 21,
    FinScan = 22,
    Ftp = 23,
    Http = 24,
    IdleScan = 25,
    Igmp = 26,
    InputValidation = 27,
    Ip = 28,
    LdapScan = 29,
    NetBiosScan = 30,
    NetworkMap = 31,
    NetworkServiceScanning = 32,
    NetworkShareDiscovery = 33,
    NetworkSniffing = 34,
    Ntp = 35,
    NullScan = 36,
    OsScan = 37,
    PasswordPolicyDiscovery = 38,
    PatchHistory = 39,
    PeripheralDeviceDiscovery = 40,
    PermissionGroupsDiscovery = 41,
    Ping = 42,
    PingScan = 43,
    PortScan = 44,
    PortSweep = 45,
    Ppp = 46,
    ProcessDiscovery = 47,
    QueryRegistry = 48,
    Rarp = 49,
    RemoteSystemDiscovery = 50,
    Rootkit = 51,
    RpcScan = 52,
    Service = 53,
    Slip = 54,
    Smtp = 55,
    SnmpSweep = 56,
    SoftwareDiscover = 57,
    SynScan = 58,
    SystemInformationDiscovery = 59,
    SystemNetworkConfigurationDiscovery = 60,
    SystemNetworkConnectionsDiscovery = 61,
    SystemOwnerUserDiscovery = 62,
    SystemServiceDiscovery = 63,
    SystemTimeDiscovery = 64,
    TcpConnect = 65,
    TraceRoute = 66,
    UnixLinux = 67,
    VirtualizationSandboxEvasion = 68,
    Vulnerability = 69,
    WebCrawler = 70,
    Windows = 71,
    WirelessActive = 72,
    WirelessPassive = 73,
    XmasScan = 74,
    Xss = 75,
}

impl CyberReconType {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::AccountDiscovery),
            2 => Some(Self::AdMalware),
            3 => Some(Self::AntivirusTrojan),
            4 => Some(Self::ApplicationWindowDiscovery),
            5 => Some(Self::ArpScan),
            6 => Some(Self::BannerGrabbing),
            7 => Some(Self::BounceScan),
            8 => Some(Self::BrowserBookmarkDiscovery),
            9 => Some(Self::CloudInfrastructureDiscovery),
            10 => Some(Self::CloudServiceDashboard),
            11 => Some(Self::CloudServiceDiscovery),
            12 => Some(Self::Compliance),
            13 => Some(Self::Csrf),
            14 => Some(Self::DatabaseInjection),
            15 => Some(Self::DatabaseStructure),
            16 => Some(Self::DbManufactureVersion),
            17 => Some(Self::Device),
            18 => Some(Self::Dns),
            19 => Some(Self::Domain),
            20 => Some(Self::DomainTrustDiscovery),
            21 => Some(Self::FileAndDirectoryDiscovery),
            22 => Some(Self::FinScan),
            23 => Some(Self::Ftp),
            24 => Some(Self::Http),
            25 => Some(Self::IdleScan),
            26 => Some(Self::Igmp),
            27 => Some(Self::InputValidation),
            28 => Some(Self::Ip),
            29 => Some(Self::LdapScan),
            30 => Some(Self::NetBiosScan),
            31 => Some(Self::NetworkMap),
            32 => Some(Self::NetworkServiceScanning),
            33 => Some(Self::NetworkShareDiscovery),
            34 => Some(Self::NetworkSniffing),
            35 => Some(Self::Ntp),
            36 => Some(Self::NullScan),
            37 => Some(Self::OsScan),
            38 => Some(Self::PasswordPolicyDiscovery),
            39 => Some(Self::PatchHistory),
            40 => Some(Self::PeripheralDeviceDiscovery),
            41 => Some(Self::PermissionGroupsDiscovery),
            42 => Some(Self::Ping),
            43 => Some(Self::PingScan),
            44 => Some(Self::PortScan),
            45 => Some(Self::PortSweep),
            46 => Some(Self::Ppp),
            47 => Some(Self::ProcessDiscovery),
            48 => Some(Self::QueryRegistry),
            49 => Some(Self::Rarp),
            50 => Some(Self::RemoteSystemDiscovery),
            51 => Some(Self::Rootkit),
            52 => Some(Self::RpcScan),
            53 => Some(Self::Service),
            54 => Some(Self::Slip),
            55 => Some(Self::Smtp),
            56 => Some(Self::SnmpSweep),
            57 => Some(Self::SoftwareDiscover),
            58 => Some(Self::SynScan),
            59 => Some(Self::SystemInformationDiscovery),
            60 => Some(Self::SystemNetworkConfigurationDiscovery),
            61 => Some(Self::SystemNetworkConnectionsDiscovery),
            62 => Some(Self::SystemOwnerUserDiscovery),
            63 => Some(Self::SystemServiceDiscovery),
            64 => Some(Self::SystemTimeDiscovery),
            65 => Some(Self::TcpConnect),
            66 => Some(Self::TraceRoute),
            67 => Some(Self::UnixLinux),
            68 => Some(Self::VirtualizationSandboxEvasion),
            69 => Some(Self::Vulnerability),
            70 => Some(Self::WebCrawler),
            71 => Some(Self::Windows),
            72 => Some(Self::WirelessActive),
            73 => Some(Self::WirelessPassive),
            74 => Some(Self::XmasScan),
            75 => Some(Self::Xss),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::AccountDiscovery => "Account Discovery",
            Self::AdMalware => "Ad Malware",
            Self::AntivirusTrojan => "Antivirus Trojan",
            Self::ApplicationWindowDiscovery => "Application Window Discovery",
            Self::ArpScan => "ARP Scan",
            Self::BannerGrabbing => "Banner Grabbing",
            Self::BounceScan => "Bounce Scan",
            Self::BrowserBookmarkDiscovery => "Browser Bookmark Discovery",
            Self::CloudInfrastructureDiscovery => "Cloud Infrastructure Discovery",
            Self::CloudServiceDashboard => "Cloud Service Dashboard",
            Self::CloudServiceDiscovery => "Cloud Service Discovery",
            Self::Compliance => "Compliance",
            Self::Csrf => "CSRF",
            Self::DatabaseInjection => "Database Injection",
            Self::DatabaseStructure => "Database Structure",
            Self::DbManufactureVersion => "DB Manufacture Version",
            Self::Device => "Device",
            Self::Dns => "DNS",
            Self::Domain => "Domain",
            Self::DomainTrustDiscovery => "Domain Trust Discovery",
            Self::FileAndDirectoryDiscovery => "File And Directory Discovery",
            Self::FinScan => "FIN Scan",
            Self::Ftp => "FTP",
            Self::Http => "HTTP",
            Self::IdleScan => "Idle Scan",
            Self::Igmp => "IGMP",
            Self::InputValidation => "Input Validation",
            Self::Ip => "IP",
            Self::LdapScan => "LDAP Scan",
            Self::NetBiosScan => "Net Bios Scan",
            Self::NetworkMap => "Network Map",
            Self::NetworkServiceScanning => "Network Service Scanning",
            Self::NetworkShareDiscovery => "Network Share Discovery",
            Self::NetworkSniffing => "Network Sniffing",
            Self::Ntp => "NTP",
            Self::NullScan => "NULL Scan",
            Self::OsScan => "OS Scan",
            Self::PasswordPolicyDiscovery => "Password Policy Discovery",
            Self::PatchHistory => "Patch History",
            Self::PeripheralDeviceDiscovery => "Peripheral Device Discovery",
            Self::PermissionGroupsDiscovery => "Permission Groups Discovery",
            Self::Ping => "Ping",
            Self::PingScan => "Ping Scan",
            Self::PortScan => "Port Scan",
            Self::PortSweep => "Port Sweep",
            Self::Ppp => "PPP",
            Self::ProcessDiscovery => "Process Discovery",
            Self::QueryRegistry => "Query Registry",
            Self::Rarp => "RARP",
            Self::RemoteSystemDiscovery => "Remote System Discovery",
            Self::Rootkit => "Rootkit",
            Self::RpcScan => "RPC Scan",
            Self::Service => "Service",
            Self::Slip => "SLIP",
            Self::Smtp => "SMTP",
            Self::SnmpSweep => "SNMP Sweep",
            Self::SoftwareDiscover => "Software Discover",
            Self::SynScan => "SYN Scan",
            Self::SystemInformationDiscovery => "System Information Discovery",
            Self::SystemNetworkConfigurationDiscovery => "System Network Configuration Discovery",
            Self::SystemNetworkConnectionsDiscovery => "System Network Connections Discovery",
            Self::SystemOwnerUserDiscovery => "System Owner User Discovery",
            Self::SystemServiceDiscovery => "System Service Discovery",
            Self::SystemTimeDiscovery => "System Time Discovery",
            Self::TcpConnect => "TCP Connect",
            Self::TraceRoute => "Trace Route",
            Self::UnixLinux => "UNIX - Linux",
            Self::VirtualizationSandboxEvasion => "Virtualization Sandbox Evasion",
            Self::Vulnerability => "Vulnerability",
            Self::WebCrawler => "Web Crawler",
            Self::Windows => "Windows",
            Self::WirelessActive => "Wireless Active",
            Self::WirelessPassive => "Wireless Passive",
            Self::XmasScan => "XMAS Scan",
            Self::Xss => "XSS",
        }
    }
}


impl Marshal for CyberReconType {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&[self.as_u8()])
    }
}

impl Unmarshal for CyberReconType {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 1];
        r.read_exact(&mut buf)?;
        Ok(Self::from_u8(buf[0]).unwrap_or(Self::AccountDiscovery))
    }
}

impl PduSize for CyberReconType {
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
        let original = CyberReconType::AccountDiscovery;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf, [1]);
        let decoded = CyberReconType::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_defaults() {
        let mut buf = Cursor::new(&[255u8]);
        let decoded = CyberReconType::unmarshal(&mut buf).unwrap();
        assert_eq!(decoded, CyberReconType::AccountDiscovery);
    }
}
