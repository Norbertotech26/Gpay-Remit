use soroban_sdk::{contracttype, symbol_short, Env, IntoVal, Symbol, Val};

const DEFAULT_STORAGE_THRESHOLD: u32 = 100_000;

#[derive(Clone, Copy)]
#[contracttype]
pub enum StorageKey {
    EntryCount,
    Threshold,
}

/// Increment or decrement the contract's tracked storage entry count.
pub fn track_storage_entry(env: &Env, added: bool) {
    let mut count: u32 = env
        .storage()
        .instance()
        .get(&StorageKey::EntryCount)
        .unwrap_or(0);
    count = if added {
        count.saturating_add(1)
    } else {
        count.saturating_sub(1)
    };
    env.storage()
        .instance()
        .set(&StorageKey::EntryCount, &count);

    let threshold: u32 = env
        .storage()
        .instance()
        .get(&StorageKey::Threshold)
        .unwrap_or(DEFAULT_STORAGE_THRESHOLD);
    if count > threshold {
        env.events().publish(
            (symbol_short!("storage"), symbol_short!("alert")),
            (count, threshold),
        );
    }
}

/// Set the storage entry threshold that emits an alert event.
pub fn set_storage_threshold(env: &Env, threshold: u32) {
    env.storage()
        .instance()
        .set(&StorageKey::Threshold, &threshold);
}

/// View the total number of tracked persistent and instance storage entries.
pub fn get_storage_size(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&StorageKey::EntryCount)
        .unwrap_or(0)
}

pub fn storage_event_payload(env: &Env) -> (u32, u32) {
    let count = get_storage_size(env);
    let threshold = env
        .storage()
        .instance()
        .get(&StorageKey::Threshold)
        .unwrap_or(DEFAULT_STORAGE_THRESHOLD);
    (count, threshold)
}

pub fn storage_alert_name() -> Symbol {
    symbol_short!("storage")
}

/// Ledgers before expiry at which a persistent entry is extended (about 7 days at 5s per ledger).
pub const PERSISTENT_TTL_THRESHOLD: u32 = 120_960;
/// Ledgers an entry is extended to on each write (about 30 days).
pub const PERSISTENT_TTL_EXTEND_TO: u32 = 518_400;

/// Write a persistent entry and extend its TTL, so data written through this
/// path does not expire after the default ~7 days.
pub fn set_persistent<K, V>(env: &Env, key: &K, value: &V)
where
    K: IntoVal<Env, Val>,
    V: IntoVal<Env, Val>,
{
    env.storage().persistent().set(key, value);
    env.storage()
        .persistent()
        .extend_ttl(key, PERSISTENT_TTL_THRESHOLD, PERSISTENT_TTL_EXTEND_TO);
}
