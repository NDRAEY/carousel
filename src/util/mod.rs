use dashmap::DashMap;
use std::collections::HashMap;

pub type NoHashMap<K, V> = HashMap<K, V, nohash_hasher::BuildNoHashHasher<K>>;
pub type NoHashDashMap<K, V> = DashMap<K, V, nohash_hasher::BuildNoHashHasher<K>>;
pub type AHashMap<K, V> = HashMap<K, V, ahash::RandomState>;
