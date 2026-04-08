use tarea1::datastructures::{Stack, Queue, HashTable};

// STACK TESTS
#[test]
fn stack_push_and_size() {
    let mut stack = Stack::new();
    stack.push(10);
    stack.push(20);
    assert_eq!(stack.size(), 2);
}

#[test]
fn stack_lifo() {
    let mut stack = Stack::new();
    stack.push(1);
    stack.push(2);
    stack.push(3);
    assert_eq!(stack.pop(), Some(3));
    assert_eq!(stack.pop(), Some(2));
    assert_eq!(stack.pop(), Some(1));
}

#[test]
fn stack_peek() {
    let mut stack = Stack::new();
    stack.push(5);
    stack.push(10);
    assert_eq!(stack.peek(), Some(&10));
    assert_eq!(stack.size(), 2);
}

#[test]
fn stack_empty() {
    let mut stack: Stack<i32> = Stack::new();
    assert_eq!(stack.pop(), None);
    assert_eq!(stack.peek(), None);
    assert!(stack.is_empty());
}

// QUEUE TESTS

#[test]
fn queue_enqueue_and_size() {
    let mut queue = Queue::new();
    queue.enqueue(1);
    queue.enqueue(2);
    assert_eq!(queue.size(), 2);
}

#[test]
fn queue_fifo() {
    let mut queue = Queue::new();
    queue.enqueue(1);
    queue.enqueue(2);
    queue.enqueue(3);
    assert_eq!(queue.dequeue(), Some(1));
    assert_eq!(queue.dequeue(), Some(2));
    assert_eq!(queue.dequeue(), Some(3));
}

#[test]
fn queue_peek() {
    let mut queue = Queue::new();
    queue.enqueue(10);
    queue.enqueue(20);
    assert_eq!(queue.peek(), Some(&10));
    assert_eq!(queue.size(), 2);
}

#[test]
fn queue_empty() {
    let mut queue: Queue<i32> = Queue::new();
    assert_eq!(queue.dequeue(), None);
    assert_eq!(queue.peek(), None);
    assert!(queue.is_empty());
}

// HASH TABLE TESTS

#[test]
fn hash_insert_and_get() {
    let mut table = HashTable::new();
    table.put("name", "Danae");
    assert_eq!(table.get(&"name"), Some(&"Danae"));
}

#[test]
fn hash_update_value() {
    let mut table = HashTable::new();
    table.put("age", 22);
    table.put("age", 23);
    assert_eq!(table.get(&"age"), Some(&23));
    assert_eq!(table.size(), 1);
}

#[test]
fn hash_remove() {
    let mut table = HashTable::new();
    table.put("city", "MTY");
    assert_eq!(table.remove(&"city"), Some("MTY"));
    assert_eq!(table.get(&"city"), None);
}

#[test]
fn hash_empty() {
    let table: HashTable<&str, i32> = HashTable::new();
    assert_eq!(table.get(&"x"), None);
    assert_eq!(table.size(), 0);
}

#[test]
fn hash_keys() {
    let mut table = HashTable::new();
    table.put("a", 1);
    table.put("b", 2);
    table.put("c", 3);
    let mut keys: Vec<&str> = table.keys().into_iter().copied().collect();
    keys.sort();
    assert_eq!(keys, vec!["a", "b", "c"]);
}

#[test]
fn hash_values() {
    let mut table = HashTable::new();
    table.put("x", 10);
    table.put("y", 20);
    table.put("z", 30);
    let mut values: Vec<i32> = table.values().into_iter().copied().collect();
    values.sort();
    assert_eq!(values, vec![10, 20, 30]);
}

#[test]
fn hash_key_exists() {
    let mut table = HashTable::new();
    table.put("key1", "value1");
    assert!(table.key_exists(&"key1"));
    assert!(!table.key_exists(&"key2"));    
}