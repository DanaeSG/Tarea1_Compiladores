use tarea1::datastructures::{Stack, Queue, HashTable};

fn main() {

    // Fila de clientes (Queue)
    println!("\n--- Fila de clientes (Queue) ---");
    let mut fila = Queue::new();
    fila.enqueue("Ana");
    fila.enqueue("Luis");
    fila.enqueue("Sofía");
    println!("Orden de llegada: Ana, Luis, Sofía");
    println!("Tamaño de la fila: {}", fila.size());
    if let Some(primero) = fila.peek() {
        println!("El primero en la fila es: {}", primero);
    }
    while !fila.is_empty() {
        println!("Sale de la fila (atendido): {}", fila.dequeue().unwrap());
        println!("Tamaño actual de la fila: {}", fila.size());
    }
    println!("La fila está vacía: {}", fila.is_empty());

    // Pila de vasos  (Stack)
    println!("\n--- Pila de vasos (Stack) ---");
    let mut vasos = Stack::new();
    vasos.push("Vaso grande");
    vasos.push("Vaso mediano");
    vasos.push("Vaso chico");
    println!("Se apilan: grande, mediano, chico (chico arriba)");
    println!("Tamaño de la pila: {}", vasos.size());
    if let Some(arriba) = vasos.peek() {
        println!("El vaso de arriba es: {}", arriba);
    }
    while !vasos.is_empty() {
        println!("Se usa: {}", vasos.pop().unwrap());
        println!("Tamaño actual de la pila: {}", vasos.size());
    }
    println!("¿Quedan vasos? {}", vasos.is_empty());

    // 3. Pedidos (HashTable)
    println!("\n--- Tabla hash de pedidos (HashTable) ---");
    let mut pedidos = HashTable::new();
    pedidos.put(1, "Café americano");
    pedidos.put(2, "Capuchino");
    pedidos.put(3, "Té chai");
    println!("Total de pedidos: {}", pedidos.size());
    println!("Pedidos actuales:");
    for k in pedidos.keys() {
        println!("Pedido #{:?}: {}", k, pedidos.get(k).unwrap());
    }
    println!("¿Existe el pedido #5? {}", pedidos.key_exists(&5));
    if let Some(pedido2) = pedidos.get(&2) {
        println!("El pedido #2 es: {}", pedido2);
    }
    println!("Actualizando pedido #2 a 'Café latte'");
    pedidos.put(2, "Café latte");
    println!("Pedido #2 actualizado: {}", pedidos.get(&2).unwrap());
    println!("Eliminando pedido #1");
    if let Some(eliminado) = pedidos.remove(&1) {
        println!("Pedido eliminado: {}", eliminado);
    }
    println!("Pedidos restantes: {}", pedidos.size());
    println!("¿La tabla de pedidos está vacía? {}", pedidos.is_empty());
}
