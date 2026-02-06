# open-dis-rs -- DIS Protocol Library for Rust

## Project Overview

New Rust implementation of the IEEE 1278.1 Distributed Interactive Simulation (DIS) protocol.
Target: DIS version 7 (IEEE 1278.1-2012) with backward compatibility for DIS 5/6 wire formats.

DIS is a binary network protocol for real-time military simulation interoperability. PDUs
(Protocol Data Units) are exchanged over UDP multicast. All wire data is big-endian.

## NON-NEGOTIABLE RULES

1. **ASCII Only**: No Unicode characters. Use straight quotes (") and hyphens (-) only.
2. **Bash is Git Bash, NOT PowerShell**. Wrap PowerShell cmdlets:
   `powershell.exe -Command "Get-ChildItem C:\path"`
3. **No emojis** in code, comments, or docs unless explicitly requested.

---

## Repository Layout

```
C:\dev\open-dis-rs\
  CLAUDE.md                       -- This file
  DIS2RUST-implementation.md      -- 8-phase implementation plan (Phases 0-4 done, 6 merged into 4)
  Cargo.toml                      -- Workspace root
  .gitignore
  Existing\                       -- Existing open-dis implementations (reference/source)
  Refs\                           -- Reference materials (specs, enumerations, tutorials)
  dis-rs\                         -- Library crate
    Cargo.toml
    src\
      lib.rs                      -- pub mod declarations
      codec.rs                    -- Marshal, Unmarshal, PduSize traits
      error.rs                    -- DisError enum
      common\                     -- 13 core record types
        mod.rs                    -- re-exports
        simulation_address.rs     -- SimulationAddress (4 bytes)
        entity_id.rs              -- EntityId (6 bytes)
        entity_type.rs            -- EntityType (8 bytes)
        vector3_float.rs          -- Vector3Float (12 bytes)
        vector3_double.rs         -- Vector3Double (24 bytes)
        euler_angles.rs           -- EulerAngles (12 bytes)
        event_id.rs               -- EventId (6 bytes)
        clock_time.rs             -- ClockTime (8 bytes)
        entity_marking.rs         -- EntityMarking (12 bytes)
        dead_reckoning_parameters.rs -- DeadReckoningParameters (40 bytes)
        variable_parameter.rs     -- VariableParameter (16 bytes)
        munition_descriptor.rs    -- MunitionDescriptor (16 bytes)
        supply_quantity.rs        -- SupplyQuantity (12 bytes)
      enumerations\               -- 517 generated enumerations (from SISO xlsx v36)
        mod.rs                    -- re-exports for all 517 enums
        pdu_type.rs               -- PduType (78 variants, u8)
        protocol_version.rs       -- ProtocolVersion (8 variants, u8)
        protocol_family.rs        -- ProtocolFamily (14 variants, u8)
        force_id.rs               -- ForceId (31 variants, u8)
        entity_kind.rs            -- EntityKind (10 variants, u8)
        platform_domain.rs        -- PlatformDomain (6 variants, u8)
        country.rs                -- Country (newtype u16, 280+ entries)
        warhead_type.rs           -- WarheadType (newtype u16, via UID override)
        fuse_type.rs              -- FuseType (newtype u16, via UID override)
        collision_type.rs         -- CollisionType (55 variants, u8)
        detonation_result.rs      -- DetonationResult (34 variants, u8)
        ...                       -- 500+ more generated enum files
      pdu\                        -- 6 PDUs + dispatch
        mod.rs                    -- Pdu enum, dispatch, Marshal/PduSize impls
        header.rs                 -- PduHeader (12 bytes)
        raw.rs                    -- RawPdu (unknown type fallback)
        entity_info\              -- Entity Information family (family=1)
          mod.rs
          entity_state.rs         -- EntityStatePdu (144+ bytes)
          collision.rs            -- CollisionPdu (60 bytes)
          collision_elastic.rs    -- CollisionElasticPdu (100 bytes)
          entity_state_update.rs  -- EntityStateUpdatePdu (72+ bytes)
        warfare\                  -- Warfare family (family=2)
          mod.rs
          fire.rs                 -- FirePdu (96 bytes)
          detonation.rs           -- DetonationPdu (104+ bytes)
  dis-rs-gen\                     -- SISO enumeration generator (Phase 4, complete)
    Cargo.toml
    src\
      main.rs                   -- CLI (clap), orchestration, file name dedup
      model.rs                  -- EnumDef, EnumEntry, WireSize data structures
      naming.rs                 -- Description -> Rust identifier sanitization
      xlsx_parser.rs            -- Read xlsx via calamine -> Vec<EnumDef>
      emitter.rs                -- EnumDef -> Rust source (two patterns)
      mod_emitter.rs            -- Generate mod.rs with all re-exports
```

---

## Existing Implementations Index (Existing\)

These are cloned open-dis repositories. Use them as reference for PDU structure,
serialization logic, and protocol semantics.

### Core Protocol Libraries

| Directory              | Language     | DIS Ver | Description                                        |
|------------------------|--------------|---------|----------------------------------------------------|
| `open-dis-java\`       | Java         | 6       | Production DIS 6 library. Manually maintained. Maven build. |
| `open-dis-cpp\`        | C++          | 6       | Production DIS 6 library. CMake build.              |
| `opendis7-java\`       | Java         | 7       | Production DIS 7 library. Auto-generated from XML.  |
| `open-dis-python\`     | Python 3     | 7       | Python DIS library. PyPI package.                   |
| `open-dis-javascript\` | JavaScript   | 6/7     | Browser-based DIS decoder. npm package.             |
| `open-dis-objectivec\` | Objective-C  | 6       | Apple platform DIS. Legacy.                         |

### Code Generators

| Directory                     | Description                                              |
|-------------------------------|----------------------------------------------------------|
| `opendis7-source-generator\`  | **PRIMARY** -- DIS 7 code generator from XML specs.      |
|                               | Input: `xml\dis_7_2012\*.xml` + `xml\SISO\` enums       |
|                               | Has Java, Python generators. Could add Rust generator.   |
| `xmlpg\`                      | **LEGACY** -- Original multi-language generator.         |
|                               | Input: `DIS2012.xml`. Generated all open-dis projects.   |
|                               | Superseded by opendis7-source-generator.                 |

### Key Files in Code Generators

**opendis7-source-generator -- DIS 7 XML Protocol Definitions:**
```
Existing\opendis7-source-generator\xml\dis_7_2012\
  DIS_7_2012.xml                                -- Master file (all classes)
  EntityInformationFamilyPdus.xml               -- EntityState, Collision, etc.
  WarfareFamilyPdus.xml                         -- Fire, Detonation
  LogisticsFamilyPdus.xml                       -- Resupply, Repair
  RadioCommunicationsFamilyPdus.xml             -- Transmitter, Signal, Receiver
  SimulationManagementFamilyPdus.xml            -- Create/Remove Entity, Start/Stop
  SimulationManagementWithReliabilityFamilyPdus.xml
  DistributedEmissionsFamilyPdus.xml            -- Electronic Emissions, Designator
  EntityManagementFamilyPdus.xml                -- Aggregate, Transfer Control
  MinefieldFamilyPdus.xml                       -- Minefield State/Query/Data
  SyntheticEnvironmentFamilyPdus.xml            -- Environment, Point/Linear/Areal Object
  InformationOperationsFamilyPdus.xml           -- Info Ops
  LiveEntityFamilyPdus.xml                      -- TSPI, Appearance
```

**opendis7-source-generator -- Generator Source:**
```
Existing\opendis7-source-generator\src-autogenerate\edu\nps\moves\dis7\source\generator\
  GenerateOpenDis7JavaPackages.java             -- Main entry point
  pdus\GeneratePdusForGivenLanguage.java        -- SAX parser, abstract model
  pdus\JavaGenerator.java                       -- Java output (145KB, reference)
  pdus\PythonGenerator.java                     -- Python output
  pdus\GeneratedClass.java                      -- Abstract PDU representation
  pdus\GeneratedClassAttribute.java             -- Field metadata
  enumerations\GenerateEnumerations.java        -- SISO enum processing
  entitytypes\GenerateEntityTypes.java          -- Entity type hierarchies
```

### Utility / Example Projects

| Directory             | Description                                               |
|-----------------------|-----------------------------------------------------------|
| `AISGW\`              | AIS-to-DIS gateway (Java). Ship tracking translation.     |
| `DISIntercomExample\` | Web audio intercom via DIS PDUs (JS/Node). WIP.           |
| `DISWebGateway\`      | DIS over websockets + Google Maps (Java/JS).              |
| `open-dis.org\`       | Project website and documentation (Markdown).             |
| `viskit\`             | Visual DES editor using Simkit (Java). Not DIS-specific.  |
| `srm\`                | SEDRIS Spatial Reference Model SDK (C/C++). Coordinates.  |

---

## Reference Materials Index (Refs\)

### Protocol Specifications

| Directory             | Description                                               |
|-----------------------|-----------------------------------------------------------|
| `dis-description\`    | Machine-readable XML protocol definitions.                |
|                       | `DIS5.xml` -- IEEE 1278-1995 (1377 lines)                |
|                       | `DIS6.xml` -- IEEE 1278.1A-1998 (3852 lines)             |
|                       | `DIS7.xml` -- IEEE 1278.1-2012 (5199 lines)              |
|                       | These define every class, field, type, and comment.       |

### Enumerations

| Directory                      | Description                                    |
|--------------------------------|------------------------------------------------|
| `dis-enumerations\`            | SISO enumeration code generator (Java).        |
|                                | `data\siso-std-010.xml` -- Master enum DB      |
|                                | `data\siso-std-010.xsd` -- XML Schema          |
|                                | `src\` -- Java generator source                |
| `siso-ref-010-enumerations\`   | Empty placeholder repo. Not populated.         |

### Tutorial / Learning

| Directory             | Description                                               |
|-----------------------|-----------------------------------------------------------|
| `dis-tutorial\`       | "DIS: The Missing Handbook" -- comprehensive guide.       |
|                       | Key files:                                                |
|                       |   `DIS_Background.md` -- History (SIMNET to IEEE)         |
|                       |   `CoordinateSystems.md` -- ECEF, WGS-84, transforms     |
|                       |   `EntityStatePDUs.md` -- Core PDU walkthrough            |
|                       |   `DeadReckoningStateUpdate.md` -- DR algorithms          |
|                       |   `Combat.md` -- Fire/Detonation PDUs                     |
|                       |   `UDPSockets.md` -- Network programming                  |
|                       |   `Networks.md` -- Multicast, broadcast                   |
|                       |   `Timestamps.md` -- DIS timestamp format                 |
|                       |   `EntityIdentifiers.md` -- Site/App/Entity IDs           |
|                       |   `EntityType.md` -- Kind/Domain/Country/Category         |
|                       |   `pduFamily\pdus.json` -- PDU hierarchy data             |

### C# Reference Implementation

| Directory             | Description                                               |
|-----------------------|-----------------------------------------------------------|
| `open-dis-csharp\`    | C# implementation (DIS 6 + 7). Good architectural ref.    |
|                       | `CSharpDis7\` -- DIS 7 PDU classes (100+)                 |
|                       | `CsharpDis6\` -- DIS 6 PDU classes                        |
|                       | Shows: marshalling, inheritance, endianness handling.      |

---

## DIS Protocol Architecture

### PDU Header (common to all PDUs)
```
Bytes  Field                  Type
0      protocolVersion        u8     (7 for DIS 7)
1      exerciseID             u8
2      pduType                u8     (enumeration)
3      protocolFamily         u8     (enumeration)
4-7    timestamp              u32
8-9    length                 u16    (total PDU length in bytes)
10     pduStatus              u8     (DIS 7 only)
11     padding                u8
```

### PDU Family Hierarchy
```
Pdu (base -- header fields)
 +-- EntityInformationFamilyPdu (family=1)
 |     EntityStatePdu, CollisionPdu, CollisionElasticPdu, EntityStateUpdatePdu
 +-- WarfareFamilyPdu (family=2)
 |     FirePdu, DetonationPdu, DirectedEnergyFirePdu
 +-- LogisticsFamilyPdu (family=3)
 |     ResupplyOfferPdu, ResupplyReceivedPdu, ResupplyCancelPdu, RepairCompletePdu, RepairResponsePdu
 +-- RadioCommunicationsFamilyPdu (family=4)
 |     TransmitterPdu, SignalPdu, ReceiverPdu, IntercomSignalPdu, IntercomControlPdu
 +-- SimulationManagementFamilyPdu (family=5)
 |     CreateEntityPdu, RemoveEntityPdu, StartResumePdu, StopFreezePdu,
 |     AcknowledgePdu, ActionRequestPdu, ActionResponsePdu, DataQueryPdu, DataPdu,
 |     SetDataPdu, EventReportPdu, CommentPdu
 +-- DistributedEmissionsFamilyPdu (family=6)
 |     ElectronicEmissionsPdu, DesignatorPdu, UnderwaterAcousticPdu
 +-- EntityManagementFamilyPdu (family=7)
 |     AggregateStatePdu, IsPartOfPdu, IsGroupOfPdu, TransferOwnershipPdu
 +-- MinefieldFamilyPdu (family=8)
 |     MinefieldStatePdu, MinefieldQueryPdu, MinefieldDataPdu, MinefieldResponseNackPdu
 +-- SyntheticEnvironmentFamilyPdu (family=9)
 |     EnvironmentalProcessPdu, PointObjectStatePdu, LinearObjectStatePdu, ArealObjectStatePdu
 +-- SimMgmtWithReliabilityFamilyPdu (family=10)
 |     Reliable variants of SimMgmt PDUs
 +-- InformationOperationsFamilyPdu (family=13)
 |     InformationOperationsActionPdu, InformationOperationsReportPdu
 +-- LiveEntityFamilyPdu (family=12)
       TSPIPdu, AppearancePdu
```

### Key Composite Types
- **EntityID**: site(u16) + application(u16) + entity(u16)
- **EntityType**: kind(u8) + domain(u8) + country(u16) + category(u8) + subcategory(u8) + specific(u8) + extra(u8)
- **Vector3Double**: x(f64) + y(f64) + z(f64) -- world coordinates (ECEF meters)
- **Vector3Float**: x(f32) + y(f32) + z(f32) -- linear velocity, angular velocity
- **EulerAngles**: psi(f32) + theta(f32) + phi(f32) -- orientation
- **ClockTime**: hour(u32) + timePastHour(u32)
- **EventID**: simulationAddress + eventNumber(u16)
- **SimulationAddress**: site(u16) + application(u16)
- **Marking**: characterSet(u8) + characters([u8; 11]) -- ASCII entity label

---

## Rust Design Guidelines

### Architecture Approach (implemented in Phases 0-4)
- Rust traits for serialization: `Marshal`, `Unmarshal`, `PduSize` in codec.rs
- Enum with variants for PDU dispatch: `Pdu` enum in pdu/mod.rs
- All wire I/O is big-endian using to_be_bytes() / from_be_bytes() (no external crate)
- `thiserror` for error handling (`DisError` in error.rs)
- Owned data in structs; Vec<VariableParameter> for variable-length lists
- #[derive(Default)] for zero-valued defaults; manual impl only for non-zero defaults
- Marshal takes &self (immutable) -- pdu_length set on local copy during serialization

### Crate Structure (suggested)
```
open-dis-rs/
  Cargo.toml
  src/
    lib.rs
    common/              -- Shared types: EntityID, EntityType, Vector3, etc.
    pdu/                 -- PDU definitions organized by family
      mod.rs             -- PduHeader, Pdu enum, dispatch
      entity_info/       -- EntityStatePdu, CollisionPdu, etc.
      warfare/           -- FirePdu, DetonationPdu, etc.
      logistics/
      radio/
      sim_mgmt/
      emissions/
      entity_mgmt/
      minefield/
      synthetic_env/
      sim_mgmt_reliability/
      info_ops/
      live_entity/
    enumerations/        -- PduType, ForceId, EntityKind, Country, etc.
    codec/               -- Marshal/Unmarshal traits and implementations
    network/             -- UDP multicast send/receive utilities
    dead_reckoning/      -- DR algorithm implementations
    coordinate/          -- ECEF/LLA/ENU coordinate transforms
```

### Key Patterns from Existing Implementations
1. Every PDU must implement marshal (struct -> bytes) and unmarshal (bytes -> struct)
2. `getMarshalledSize()` must exactly match actual marshalled byte count
3. Variable-length fields use a count field followed by that many items
4. PDU header `length` field = total marshalled size of entire PDU
5. Pad to 64-bit boundaries where required by spec
6. EntityStatePdu is the most common PDU -- optimize it first

### Testing Strategy
- Round-trip tests: create PDU -> marshal -> unmarshal -> compare
- Known-good byte vectors from Java/C++ implementations for cross-language validation
- Property-based testing with `proptest` for fuzzing marshal/unmarshal
- Ensure marshalled size matches header length field

---

## Build and Tooling

- **Rust edition**: 2021
- **MSRV**: TBD
- **Actual dependencies** (as of Phase 4):
  - dis-rs: `thiserror = "2"` (runtime), `proptest = "1"` (dev)
  - dis-rs-gen: `calamine = "0.26"`, `clap = "4"`, `heck = "0.5"`, `quick-xml = "0.37"`
- **Not used** (decided during implementation):
  - `bytes` -- Not needed; Vec<u8> + Cursor sufficient
  - `byteorder` -- Not needed; to_be_bytes()/from_be_bytes() in std since Rust 1.32
  - `num-derive`/`num-traits` -- Not needed; hand-written from_u8/as_u8 conversions
  - `socket2` -- Deferred to networking phase (not yet planned)

---

## Quick Reference: Where to Find Things

| Need                          | Look here                                                  |
|-------------------------------|------------------------------------------------------------|
| PDU field definitions         | `Existing\opendis7-source-generator\xml\dis_7_2012\`       |
| PDU XML schema (all classes)  | `Refs\dis-description\DIS7.xml`                            |
| Enumeration values (primary)  | `SISO-REF-010-2025 Enumerations v36.xlsx` (project root)   |
| Enumeration values (legacy)   | `Refs\dis-enumerations\data\siso-std-010.xml`              |
| Serialization logic (Java)    | `Existing\open-dis-java\src\main\java\edu\nps\moves\dis\`  |
| Serialization logic (C++)     | `Existing\open-dis-cpp\src\dis6\` and `src\dis7\`          |
| Serialization logic (C#)      | `Refs\open-dis-csharp\CSharpDis7\`                         |
| DIS 7 Java (auto-generated)   | `Existing\opendis7-java\src\`                              |
| Dead reckoning algorithms     | `Existing\open-dis-java\src\...\deadreckoning\`            |
| Coordinate transforms         | `Existing\srm\` and `open-dis-java\...\spatial\`           |
| Protocol tutorial             | `Refs\dis-tutorial\`                                       |
| Code generator architecture   | `Existing\opendis7-source-generator\src-autogenerate\`     |
