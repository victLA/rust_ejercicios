//devuelve referencia al primer elemento
fn primero<T>(items: &[T]) -> Option<&T> {
    items.first()
}

fn intercambiar<A, B>(par: (A, B)) -> (B, A) {
    let (a, b) = par;
    (b, a)
}
fn contar<T: PartialEq>(items: &[T], objetivo: &T) -> usize {
    items.iter().filter(|item| *item == objetivo).count()
    //items.iter().fold(0, |acc, i| if i == objetivo { acc + 1 } else { acc })
}


fn main() {
    //primer valor
    println!("{:?}", primero(&[1, 2, 3]));
    println!("{:?}", primero::<i32>(&[]));
    assert_eq!(primero(&[1, 2, 3]), Some(&1));
    assert_eq!(primero(&["a", "b"]), Some(&"a"));
    assert_eq!(primero::<i32>(&[]), None);

    //intercambio
    assert_eq!(intercambiar((1, "uno")), ("uno", 1));
    println!("{:?}", intercambiar((1, 7)));
    println!("{:?}", intercambiar((1, "uno")));

    //buscar y contar
    assert_eq!(contar(&[1, 2, 1, 3, 1], &1), 3);
    assert_eq!(contar(&["a", "b"], &"c"), 0);

}
