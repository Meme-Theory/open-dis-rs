use crate::codec::{Marshal, PduSize, Unmarshal};
use std::io::{self, Read, Write};

/// Extension Record Types [UID 99] (SISO-REF-010 uid 99)
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtensionRecordTypes(pub u16);

#[allow(non_upper_case_globals)]
impl ExtensionRecordTypes {
    pub const NotSpecified: Self = Self(0);
    pub const ArticulatedParts: Self = Self(2000);
    pub const AttachedParts: Self = Self(2001);
    pub const EntityAssociation: Self = Self(2002);
    pub const EntityType: Self = Self(2003);
    pub const Separation: Self = Self(2004);
    pub const PointObject: Self = Self(2005);
    pub const LinearObject: Self = Self(2006);
    pub const ArealObject: Self = Self(2007);
    pub const CombinedParabolicCircularDra: Self = Self(2010);
    pub const CombinedParabolicCircularDraVelocity: Self = Self(2011);
    pub const ReferencedEntity: Self = Self(2015);
    pub const RelativeEntityLocation: Self = Self(2016);
    pub const RelativeEntityLocationWithSystemId: Self = Self(2017);
    pub const SourceLocation: Self = Self(2018);
    pub const SourceLocationOrientation: Self = Self(2019);
    pub const MultipleStaticEntity: Self = Self(2020);
    pub const MultipleMovingEntity: Self = Self(2021);
    pub const MultipleAcceleratingEntity: Self = Self(2022);
    pub const MultiplePointObject: Self = Self(2023);
    pub const EntityAppearance: Self = Self(2030);
    pub const EntityCapabilities: Self = Self(2031);
    pub const EntityMarking: Self = Self(2032);
    pub const EntityMarkingWithEntityNumber: Self = Self(2033);
    pub const EntityDecal: Self = Self(2034);
    pub const IrSetup: Self = Self(2035);
    pub const IrRadiantIntensity: Self = Self(2036);
    pub const DetailedDamage: Self = Self(2037);
    pub const DetailedEntityColor: Self = Self(2038);
    pub const DetailedLighting: Self = Self(2039);
    pub const DetailedStyles: Self = Self(2040);
    pub const EquipmentSelection: Self = Self(2041);
    pub const HighFidelityThermal: Self = Self(2045);
    pub const CollisionElastic: Self = Self(2500);
    pub const LogicalObjectRole: Self = Self(2600);
    pub const LogicalObjectPhysicalAssociation: Self = Self(2601);
    pub const LogicalObjectRelationship: Self = Self(2602);
    pub const LogicalObjectLongName: Self = Self(2603);
    pub const HighFidelityHaveQuick: Self = Self(3000);
    pub const CryptoSystem: Self = Self(3003);
    pub const BeamAntennaPattern: Self = Self(3004);
    pub const EncodedAudio: Self = Self(3100);
    pub const DatabaseIndex: Self = Self(3101);
    pub const IntercomGroupDestination: Self = Self(3201);
    pub const IntercomGroupAssignment: Self = Self(3202);
    pub const LogicalNetworkName: Self = Self(3300);
    pub const LogicalNetworkEntityRelationship: Self = Self(3301);
    pub const LogicalNetworkChannelsRelationship: Self = Self(3302);
    pub const LogicalNetworkChannelName: Self = Self(3303);
    pub const LogicalNetworkChannelAndPhysNetworkRelationship: Self = Self(3304);
    pub const PhysicalNetworkDefinition: Self = Self(3305);
    pub const PhysicalNetworkName: Self = Self(3306);
    pub const PhysicalNetworkEntityRelationship: Self = Self(3307);
    pub const C2Message: Self = Self(3310);
    pub const RulesOfEngagementObject: Self = Self(3311);
    pub const CandidateObjectMessage: Self = Self(3312);
    pub const BoundedRegionMessage: Self = Self(3313);
    pub const AngularRegionMessage: Self = Self(3314);
    pub const TrackObject: Self = Self(3315);
    pub const SetOfTrackObjects: Self = Self(3316);
    pub const SetOfCandidateObjects: Self = Self(3317);
    pub const Link16ModulationParameters: Self = Self(3400);
    pub const Link16MessageData: Self = Self(3401);
    pub const Link16RttData: Self = Self(3402);
    pub const Link16VoiceData: Self = Self(3403);
    pub const EeBeam: Self = Self(3503);
    pub const JammerParameters: Self = Self(3504);
    pub const UniversalScanData: Self = Self(3505);
    pub const PulseTableDefinition: Self = Self(3506);
    pub const BeamShapeDefinition: Self = Self(3507);
    pub const FundamentalParametersList: Self = Self(3508);
    pub const AzElList: Self = Self(3509);
    pub const BeamActivity: Self = Self(3510);
    pub const JammerActivation: Self = Self(3511);
    pub const JammerFalseTargets: Self = Self(3512);
    pub const JammerTriggered: Self = Self(3513);
    pub const BlankingSectors: Self = Self(3514);
    pub const AngleDeceptionParameters: Self = Self(3515);
    pub const RangeDeception: Self = Self(3516);
    pub const VelocityDeception: Self = Self(3517);
    pub const FalseTargetsParameters: Self = Self(3518);
    pub const DePrecisionAimpoint: Self = Self(4000);
    pub const DeAreaAimpoint: Self = Self(4001);
    pub const MunitionDetonationDescriptor: Self = Self(4200);
    pub const ExplosionDescriptor: Self = Self(4201);
    pub const DeDamageDescription: Self = Self(4500);
    pub const IffExtendedSquitterAirbornePositionReport: Self = Self(5003);
    pub const IffExtendedSquitterAirborneVelocityReport: Self = Self(5004);
    pub const IffExtendedSquitterIdentificationReport: Self = Self(5006);
    pub const IffMarkXiiTransponder: Self = Self(5015);
    pub const IffMarkXiiInterrogator: Self = Self(5016);
    pub const IffAtcrbsTransponder: Self = Self(5017);
    pub const IffAtcrbsInterrogator: Self = Self(5018);
    pub const IffMode5Transponder: Self = Self(5019);
    pub const IffMode5Interrogator: Self = Self(5020);
    pub const IffModeSTransponder: Self = Self(5021);
    pub const IffModeSInterrogator: Self = Self(5022);
    pub const IffTcasAcasData: Self = Self(5023);
    pub const IffRrbTransponder: Self = Self(5024);
    pub const IffSovietTransponder: Self = Self(5025);
    pub const IffSovietInterrogator: Self = Self(5026);
    pub const IffEmissionsData: Self = Self(5027);
    pub const IffAntennaLocation: Self = Self(5028);
    pub const IffCryptoControl: Self = Self(5029);
    pub const IffMode5STransponderLocation: Self = Self(5030);
    pub const IffTransponderLocationError: Self = Self(5031);
    pub const IffExtendedSquitterSurfacePositionReport: Self = Self(5034);
    pub const IffExtendedSquitterEventDrivenReport: Self = Self(5036);
    pub const IffGicb: Self = Self(5037);
    pub const IffInteractiveMode4: Self = Self(5038);
    pub const IffInteractiveMode5: Self = Self(5039);
    pub const IffInteractiveModeS: Self = Self(5040);
    pub const IoEffect: Self = Self(5500);
    pub const IoCommunicationsNode: Self = Self(5501);
    pub const SupplyQuantity: Self = Self(6000);
    pub const LaserBeam: Self = Self(6500);
    pub const UaShafts: Self = Self(7000);
    pub const UaAdditionalPassiveActivity: Self = Self(7001);
    pub const UaSystem: Self = Self(7002);
    pub const TransferRecords: Self = Self(7500);
    pub const OwnershipStatus: Self = Self(7501);
    pub const MunitionList: Self = Self(7502);
    pub const EngineFuelList: Self = Self(7503);
    pub const StorageFuelList: Self = Self(7504);
    pub const ExpendableList: Self = Self(7505);
    pub const LaunchedMunition: Self = Self(7506);
    pub const AssociationList: Self = Self(7507);
    pub const SensorList: Self = Self(7508);
    pub const MunitionReloadList: Self = Self(7509);
    pub const EngineFuelReloadList: Self = Self(7510);
    pub const StorageFuelReloadList: Self = Self(7511);
    pub const ExpendableReloadList: Self = Self(7512);
    pub const ConstituentEntity: Self = Self(7800);
    pub const Subaggregate: Self = Self(7801);
    pub const SilentAggregateSystem: Self = Self(7802);
    pub const SilentEntitySystem: Self = Self(7803);
    pub const BoundingSphere: Self = Self(8000);
    pub const Cone1Geometry: Self = Self(8001);
    pub const Cone2Geometry: Self = Self(8002);
    pub const Ellipsoid1Geometry: Self = Self(8003);
    pub const Ellipsoid2Geometry: Self = Self(8004);
    pub const GaussianPlumeGeometry: Self = Self(8005);
    pub const GaussianPuffGeometry: Self = Self(8006);
    pub const Line1Geometry: Self = Self(8007);
    pub const Line2Geometry: Self = Self(8008);
    pub const Point1Geometry: Self = Self(8009);
    pub const Point2Geometry: Self = Self(8010);
    pub const Rectangular1Geometry: Self = Self(8011);
    pub const Rectangular2Geometry: Self = Self(8012);
    pub const Rectangular3Geometry: Self = Self(8013);
    pub const Rectangular4Geometry: Self = Self(8014);
    pub const Sphere1Geometry: Self = Self(8015);
    pub const Sphere2Geometry: Self = Self(8016);
    pub const UniformGeometry: Self = Self(8017);
    pub const GaussianPuffGeometry2: Self = Self(8018);
    pub const CombicState: Self = Self(8030);
    pub const FlareState: Self = Self(8031);
    pub const BiologicalAgentState: Self = Self(8032);
    pub const ChemicalLiquidState: Self = Self(8033);
    pub const ChemicalVaporState: Self = Self(8034);
    pub const ObscurantState: Self = Self(8035);
    pub const RadiologicalState: Self = Self(8036);
    pub const CombinedWeather: Self = Self(8201);
    pub const Cloud: Self = Self(8202);
    pub const Visibility: Self = Self(8203);
    pub const TempBaroHumidity: Self = Self(8204);
    pub const Wind: Self = Self(8205);
    pub const WeatherEvents: Self = Self(8206);
    pub const Atmospheric: Self = Self(8207);
    pub const MaritimeSurfaceCondition: Self = Self(8208);
    pub const WaveState: Self = Self(8209);
    pub const TerrestrialSurfaceCondition: Self = Self(8210);
    pub const RoundedRectangeRegion: Self = Self(8220);
    pub const RectangularRegion: Self = Self(8221);
    pub const PolygonRegion: Self = Self(8222);
    pub const FixedLinearRegion: Self = Self(8223);
    pub const VariableLinearRegion: Self = Self(8224);
    pub const CircularRegion: Self = Self(8225);
    pub const LayerGeometry: Self = Self(8226);
    pub const RegionRotation: Self = Self(8230);
    pub const RegionRotationRate: Self = Self(8231);
    pub const RegionLinearVelocity: Self = Self(8232);
    pub const RegionGroup: Self = Self(8233);
    pub const RegularGridAxisDescriptor: Self = Self(8500);
    pub const GeodeticGridDescriptor: Self = Self(8501);
    pub const HorizontalCartesianAxis: Self = Self(8502);
    pub const RegularVerticalAxisDescription: Self = Self(8510);
    pub const IrregularVerticalAxisDescriptor: Self = Self(8511);
    pub const VerticalLayerDescriptor: Self = Self(8512);
    pub const HeightMap: Self = Self(8513);
    pub const GriddedData2dWind: Self = Self(8520);
    pub const GriddedData3dWind: Self = Self(8521);
    pub const Precipitation: Self = Self(8522);
    pub const TemperaturePressure: Self = Self(8523);
    pub const RelativeHumidity: Self = Self(8524);
    pub const ScaledVisibility: Self = Self(8525);
    pub const UnscaledVisibility: Self = Self(8526);
    pub const RecordTypeQuery: Self = Self(9000);
    pub const DataQueryDatumIDs: Self = Self(9001);
    pub const FixedDatum32Bit: Self = Self(9002);
    pub const FixedDatum64Bit: Self = Self(9003);
    pub const VariableDatum: Self = Self(9004);
    pub const MultipleActionId: Self = Self(9005);
    pub const ReceptionStatus: Self = Self(9006);
    pub const RadarTrackPerception: Self = Self(9007);
    pub const ApplicationState: Self = Self(9100);
    pub const ApplicationMode: Self = Self(9101);
    pub const ApplicationStatusExtensionRecord: Self = Self(9102);
    pub const ApplicationStatusTypeDescriptionExtensionRecord: Self = Self(9103);
    pub const ApplicationStatusDescriptionExtensionRecord: Self = Self(9104);
    pub const ApplicationStatusCapabilityExtensionRecord: Self = Self(9105);
    pub const ApplicationStatusHeartbeatRequestExtensionRecord: Self = Self(9106);
    pub const ApplicationInitializationDataExtensionRecord: Self = Self(9107);
    pub const ExerciseIdExtensionRecord: Self = Self(9108);
    pub const ApplicationCapabilityExtensionRecord: Self = Self(9109);
    pub const AssetIdExtensionRecord: Self = Self(9111);
    pub const SetCheckpointExtensionRecord: Self = Self(9112);
    pub const RestoreCheckpointExtensionRecord: Self = Self(9113);
    pub const StealthViewMode: Self = Self(9125);
    pub const StealthLocationOrientation: Self = Self(9126);
    pub const StealthAttachment: Self = Self(9127);
    pub const StealthDeadReckoningParameters: Self = Self(9128);
    pub const StealthFieldOfView: Self = Self(9129);
    pub const StealthEyepoint: Self = Self(9130);
    pub const StealthFlyToLocation: Self = Self(9131);
    pub const StealthId: Self = Self(9132);
    pub const GatewayInformationRequest: Self = Self(9150);
    pub const GatewaySupportedDialects: Self = Self(9151);
    pub const GatewayDialectIndexReport: Self = Self(9152);
    pub const GatewayDestinationInformation: Self = Self(9153);
    pub const GatewayGeneralInformation: Self = Self(9154);
    pub const GatewayEntityProximityFilterInformation: Self = Self(9155);
    pub const GatewayEntityProximityFilters: Self = Self(9156);
    pub const GatewayStaticGeographicFilterInformation: Self = Self(9157);
    pub const GatewayStaticGeographicFilterExtents: Self = Self(9158);
    pub const GatewayDynamicGeographicFilterInformation: Self = Self(9159);
    pub const GatewayDynamicGeographicFilterExtents: Self = Self(9160);

    pub fn description(self) -> &'static str {
        match self.0 {
            0 => "Not Specified",
            2000 => "Articulated Parts",
            2001 => "Attached Parts",
            2002 => "Entity Association",
            2003 => "Entity Type",
            2004 => "Separation",
            2005 => "Point Object",
            2006 => "Linear Object",
            2007 => "Areal Object",
            2010 => "Combined Parabolic/Circular DRA",
            2011 => "Combined Parabolic/Circular DRA Velocity",
            2015 => "Referenced Entity",
            2016 => "Relative Entity Location",
            2017 => "Relative Entity Location with System ID",
            2018 => "Source Location",
            2019 => "Source Location/Orientation",
            2020 => "Multiple Static Entity",
            2021 => "Multiple Moving Entity",
            2022 => "Multiple Accelerating Entity",
            2023 => "Multiple Point Object",
            2030 => "Entity Appearance",
            2031 => "Entity Capabilities",
            2032 => "Entity Marking",
            2033 => "Entity Marking with Entity Number",
            2034 => "Entity Decal",
            2035 => "IR Setup",
            2036 => "IR Radiant Intensity",
            2037 => "Detailed Damage",
            2038 => "Detailed Entity Color",
            2039 => "Detailed Lighting",
            2040 => "Detailed Styles",
            2041 => "Equipment Selection",
            2045 => "High-Fidelity Thermal",
            2500 => "Collision-Elastic",
            2600 => "Logical Object Role",
            2601 => "Logical Object Physical Association",
            2602 => "Logical Object Relationship",
            2603 => "Logical Object Long Name",
            3000 => "High-fidelity HAVE QUICK",
            3003 => "Crypto System",
            3004 => "Beam Antenna Pattern",
            3100 => "Encoded Audio",
            3101 => "Database Index",
            3201 => "Intercom Group Destination",
            3202 => "Intercom Group Assignment",
            3300 => "Logical Network Name",
            3301 => "Logical Network Entity Relationship",
            3302 => "Logical Network Channels Relationship",
            3303 => "Logical Network Channel Name",
            3304 => "Logical Network Channel and Phys Network Relationship",
            3305 => "Physical Network Definition",
            3306 => "Physical Network Name",
            3307 => "Physical Network Entity Relationship",
            3310 => "C2 Message",
            3311 => "Rules of Engagement Object",
            3312 => "Candidate Object Message",
            3313 => "Bounded Region Message",
            3314 => "Angular Region Message",
            3315 => "Track Object",
            3316 => "Set of Track Objects",
            3317 => "Set of Candidate Objects",
            3400 => "Link 16 Modulation Parameters",
            3401 => "Link 16 Message Data",
            3402 => "Link 16 RTT Data",
            3403 => "Link 16 Voice Data",
            3503 => "EE Beam",
            3504 => "Jammer Parameters",
            3505 => "Universal Scan Data",
            3506 => "Pulse Table Definition",
            3507 => "Beam Shape Definition",
            3508 => "Fundamental Parameters List",
            3509 => "Az/El List",
            3510 => "Beam Activity",
            3511 => "Jammer Activation",
            3512 => "Jammer False Targets",
            3513 => "Jammer Triggered",
            3514 => "Blanking Sectors",
            3515 => "Angle Deception Parameters",
            3516 => "Range Deception",
            3517 => "Velocity Deception",
            3518 => "False Targets Parameters",
            4000 => "DE Precision Aimpoint",
            4001 => "DE Area Aimpoint",
            4200 => "Munition Detonation Descriptor",
            4201 => "Explosion Descriptor",
            4500 => "DE Damage Description",
            5003 => "IFF Extended Squitter Airborne Position Report",
            5004 => "IFF Extended Squitter Airborne Velocity Report",
            5006 => "IFF Extended Squitter Identification Report",
            5015 => "IFF Mark XII Transponder",
            5016 => "IFF Mark XII Interrogator",
            5017 => "IFF ATCRBS Transponder",
            5018 => "IFF ATCRBS Interrogator",
            5019 => "IFF Mode 5 Transponder",
            5020 => "IFF Mode 5 Interrogator",
            5021 => "IFF Mode S Transponder",
            5022 => "IFF Mode S Interrogator",
            5023 => "IFF TCAS/ACAS Data",
            5024 => "IFF RRB Transponder",
            5025 => "IFF Soviet Transponder",
            5026 => "IFF Soviet Interrogator",
            5027 => "IFF Emissions Data",
            5028 => "IFF Antenna Location",
            5029 => "IFF Crypto Control",
            5030 => "IFF Mode 5/S Transponder Location",
            5031 => "IFF Transponder Location Error",
            5034 => "IFF Extended Squitter Surface Position Report",
            5036 => "IFF Extended Squitter Event-Driven Report",
            5037 => "IFF GICB",
            5038 => "IFF Interactive Mode 4",
            5039 => "IFF Interactive Mode 5",
            5040 => "IFF Interactive Mode S",
            5500 => "IO Effect",
            5501 => "IO Communications Node",
            6000 => "Supply Quantity",
            6500 => "Laser Beam",
            7000 => "UA Shafts",
            7001 => "UA Additional Passive Activity",
            7002 => "UA System",
            7500 => "Transfer Records",
            7501 => "Ownership Status",
            7502 => "Munition List",
            7503 => "Engine Fuel List",
            7504 => "Storage Fuel List",
            7505 => "Expendable List",
            7506 => "Launched Munition",
            7507 => "Association List",
            7508 => "Sensor List",
            7509 => "Munition Reload List",
            7510 => "Engine Fuel Reload List",
            7511 => "Storage Fuel Reload List",
            7512 => "Expendable Reload List",
            7800 => "Constituent Entity",
            7801 => "Subaggregate",
            7802 => "Silent Aggregate System",
            7803 => "Silent Entity System",
            8000 => "Bounding Sphere",
            8001 => "Cone 1 Geometry",
            8002 => "Cone 2 Geometry",
            8003 => "Ellipsoid 1 Geometry",
            8004 => "Ellipsoid 2 Geometry",
            8005 => "Gaussian Plume Geometry",
            8006 => "Gaussian Puff Geometry",
            8007 => "Line 1 Geometry",
            8008 => "Line 2 Geometry",
            8009 => "Point 1 Geometry",
            8010 => "Point 2 Geometry",
            8011 => "Rectangular 1 Geometry",
            8012 => "Rectangular 2 Geometry",
            8013 => "Rectangular 3 Geometry",
            8014 => "Rectangular 4 Geometry",
            8015 => "Sphere 1 Geometry",
            8016 => "Sphere 2 Geometry",
            8017 => "Uniform Geometry",
            8018 => "Gaussian Puff Geometry 2",
            8030 => "COMBIC State",
            8031 => "Flare State",
            8032 => "Biological Agent State",
            8033 => "Chemical Liquid State",
            8034 => "Chemical Vapor State",
            8035 => "Obscurant State",
            8036 => "Radiological State",
            8201 => "Combined Weather",
            8202 => "Cloud",
            8203 => "Visibility",
            8204 => "Temp-Baro-Humidity",
            8205 => "Wind",
            8206 => "Weather Events",
            8207 => "Atmospheric",
            8208 => "Maritime Surface Condition",
            8209 => "Wave State",
            8210 => "Terrestrial Surface Condition",
            8220 => "Rounded Rectange Region",
            8221 => "Rectangular Region",
            8222 => "Polygon Region",
            8223 => "Fixed Linear Region",
            8224 => "Variable Linear Region",
            8225 => "Circular Region",
            8226 => "Layer Geometry",
            8230 => "Region Rotation",
            8231 => "Region Rotation Rate",
            8232 => "Region Linear Velocity",
            8233 => "Region Group",
            8500 => "Regular Grid Axis Descriptor",
            8501 => "Geodetic Grid Descriptor",
            8502 => "Horizontal Cartesian Axis",
            8510 => "Regular Vertical Axis Description",
            8511 => "Irregular Vertical Axis Descriptor",
            8512 => "Vertical Layer Descriptor",
            8513 => "Height Map",
            8520 => "Gridded Data 2D Wind",
            8521 => "Gridded Data 3D Wind",
            8522 => "Precipitation",
            8523 => "Temperature Pressure",
            8524 => "Relative Humidity",
            8525 => "Scaled Visibility",
            8526 => "Unscaled Visibility",
            9000 => "Record Type Query",
            9001 => "Data Query Datum IDs",
            9002 => "Fixed Datum 32-bit",
            9003 => "Fixed Datum 64-bit",
            9004 => "Variable Datum",
            9005 => "Multiple Action ID",
            9006 => "Reception Status",
            9007 => "Radar Track Perception",
            9100 => "Application State",
            9101 => "Application Mode",
            9102 => "Application Status extension record",
            9103 => "Application Status Type Description extension record",
            9104 => "Application Status Description extension record",
            9105 => "Application Status Capability extension record",
            9106 => "Application Status Heartbeat Request extension record",
            9107 => "Application Initialization Data extension record",
            9108 => "Exercise ID extension record",
            9109 => "Application Capability extension record",
            9111 => "Asset ID extension record",
            9112 => "Set Checkpoint extension record",
            9113 => "Restore Checkpoint extension record",
            9125 => "Stealth View Mode",
            9126 => "Stealth Location/Orientation",
            9127 => "Stealth Attachment",
            9128 => "Stealth Dead Reckoning Parameters",
            9129 => "Stealth Field Of View (FOV)",
            9130 => "Stealth Eyepoint",
            9131 => "Stealth Fly To Location",
            9132 => "Stealth ID",
            9150 => "Gateway Information Request",
            9151 => "Gateway Supported Dialects",
            9152 => "Gateway Dialect Index Report",
            9153 => "Gateway Destination Information",
            9154 => "Gateway General Information",
            9155 => "Gateway Entity Proximity Filter Information",
            9156 => "Gateway Entity Proximity Filters",
            9157 => "Gateway Static Geographic Filter Information",
            9158 => "Gateway Static Geographic Filter Extents",
            9159 => "Gateway Dynamic Geographic Filter Information",
            9160 => "Gateway Dynamic Geographic Filter Extents",
            _ => "Unknown",
        }
    }
}

impl Marshal for ExtensionRecordTypes {
    fn marshal(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0.to_be_bytes())
    }
}

impl Unmarshal for ExtensionRecordTypes {
    fn unmarshal(r: &mut impl Read) -> io::Result<Self> {
        let mut buf = [0u8; 2];
        r.read_exact(&mut buf)?;
        Ok(Self(u16::from_be_bytes(buf)))
    }
}

impl PduSize for ExtensionRecordTypes {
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
        let original = ExtensionRecordTypes::NotSpecified;
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        assert_eq!(buf.len(), 2);
        let decoded = ExtensionRecordTypes::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
    }

    #[test]
    fn unknown_value_preserved() {
        let original = ExtensionRecordTypes(9999);
        let mut buf = Vec::new();
        original.marshal(&mut buf).unwrap();
        let decoded = ExtensionRecordTypes::unmarshal(&mut Cursor::new(&buf)).unwrap();
        assert_eq!(original, decoded);
        assert_eq!(decoded.description(), "Unknown");
    }
}
