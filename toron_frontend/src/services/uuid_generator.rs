use super::IdGenerator;
use crate::models::{ContributionId, TaskId};

/// Generates random version 4 UUIDs, unique across sessions (unlike [`super::SequentialIdGenerator`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct UuidGenerator;

impl UuidGenerator {
    fn next_uuid() -> String {
        let mut bytes = [0u8; 16];
        for chunk in bytes.chunks_mut(4) {
            chunk.copy_from_slice(&random_u32().to_be_bytes());
        }
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        format!(
            "{}-{}-{}-{}-{}",
            &hex[0..8],
            &hex[8..12],
            &hex[12..16],
            &hex[16..20],
            &hex[20..32]
        )
    }
}

impl IdGenerator for UuidGenerator {
    fn next_task_id(&mut self) -> TaskId {
        TaskId::parse(&Self::next_uuid()).expect("a UUID is never empty")
    }

    fn next_contribution_id(&mut self) -> ContributionId {
        ContributionId::parse(&Self::next_uuid()).expect("a UUID is never empty")
    }
}

#[cfg(target_arch = "wasm32")]
fn random_u32() -> u32 {
    (js_sys::Math::random() * 4_294_967_296.0) as u32
}

#[cfg(not(target_arch = "wasm32"))]
fn random_u32() -> u32 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn generates_version_4_uuids() {
        let id = UuidGenerator.next_task_id().to_string();
        assert_eq!(id.len(), 36);
        assert_eq!(id.as_bytes()[14], b'4');
        assert!(matches!(id.as_bytes()[19], b'8' | b'9' | b'a' | b'b'));
    }

    #[test]
    fn generates_distinct_ids() {
        let mut generator = UuidGenerator;
        let ids: HashSet<String> = (0..1000)
            .map(|_| generator.next_task_id().to_string())
            .collect();
        assert_eq!(ids.len(), 1000);
    }
}
