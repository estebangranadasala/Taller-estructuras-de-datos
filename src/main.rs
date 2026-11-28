use std::rc::Rc;
use std::cell::RefCell;
use std::io::{self, Read};

type Link = Option<Rc<RefCell<Node>>>;

struct Node {
    data: i32,
    next: Link,
}

fn next(node: &Link) -> Link {
    node.as_ref()
        .and_then(|n| n.borrow().next.clone())
}

fn has_cycle(head: Link) -> i32 {
    let mut slow = head.clone();
    let mut fast = head;

    loop {
        slow = next(&slow);
        fast = next(&next(&fast));

        match (&slow, &fast) {
            (Some(s), Some(f)) => {
                if Rc::ptr_eq(s, f) {
                    return 1;
                }
            }
            _ => return 0,
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let tests: usize = iter.next().unwrap().parse().unwrap();

    for _ in 0..tests {
        let index: i32 = iter.next().unwrap().parse().unwrap();
        let n: usize = iter.next().unwrap().parse().unwrap();

        let mut nodes = Vec::new();

        // Crear los nodos
        for _ in 0..n {
            let data: i32 = iter.next().unwrap().parse().unwrap();

            nodes.push(Rc::new(RefCell::new(Node {
                data,
                next: None,
            })));
        }

        // Conectar los nodos
        for i in 1..n {
            nodes[i - 1].borrow_mut().next =
                Some(nodes[i].clone());
        }

        // Crear el ciclo, si corresponde
        if n > 0 && index >= 0 && (index as usize) < n {
            nodes[n - 1].borrow_mut().next =
                Some(nodes[index as usize].clone());
        }

        // Ejecutar el algoritmo de Floyd
        let head = nodes.first().cloned();

        println!("{}", has_cycle(head));

        // Romper el ciclo para liberar memoria
        if let Some(last) = nodes.last() {
            last.borrow_mut().next = None;
        }
    }
}