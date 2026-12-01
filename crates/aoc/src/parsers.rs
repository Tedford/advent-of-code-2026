use std::collections::HashMap;
use std::hash::Hash;
use std::ops::AddAssign;
use std::str::FromStr;

pub fn to_hash<K, V>(input: &[String]) -> HashMap<K, V>
where
    K: FromStr + Eq + Hash,
    K::Err: std::fmt::Debug,
    V: AddAssign + From<u8>,
{
    input.iter().map(|s: &String| s.parse::<K>().unwrap()).fold(HashMap::new(), |mut map, item|{
        map.entry(item).and_modify(|e| { *e += V::from(1u8) }).or_insert(V::from(1u8));
        map
    })
}