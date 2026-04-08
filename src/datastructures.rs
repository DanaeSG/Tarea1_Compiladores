// src/datastructures.rs

use std::collections::VecDeque;
use indexmap::IndexMap;

// STACK 
pub struct Stack<T> {
    data: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { data: Vec::new() }
    }
    pub fn push(&mut self, value: T) {
        self.data.push(value);
    }
    pub fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }
    pub fn peek(&self) -> Option<&T> {
        self.data.last()
    }
    pub fn size(&self) -> usize {
        self.data.len()
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

// QUEUE 
pub struct Queue<T> {
    data: VecDeque<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Queue { data: VecDeque::new() }
    }
    pub fn enqueue(&mut self, value: T) {
        self.data.push_back(value);
    }
    pub fn dequeue(&mut self) -> Option<T> {
        self.data.pop_front()
    }
    pub fn peek(&self) -> Option<&T> {
        self.data.front()
    }
    pub fn size(&self) -> usize {
        self.data.len()
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

// HASH TABLE ORDENADA
pub struct HashTable<K, V> {
    data: IndexMap<K, V>,
}

impl<K: std::hash::Hash + Eq, V> HashTable<K, V> {
    pub fn new() -> Self {
        HashTable { data: IndexMap::new() }
    }
    pub fn put(&mut self, key: K, value: V) {
        self.data.insert(key, value);
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        self.data.get(key)
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.data.shift_remove(key)
    }
    pub fn size(&self) -> usize {
        self.data.len()
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn keys(&self) -> Vec<&K> {
        self.data.keys().collect()
    }
    pub fn values(&self) -> Vec<&V> {
        self.data.values().collect()
    }
    pub fn key_exists(&self, key: &K) -> bool {
        self.data.contains_key(key)
    }
}
