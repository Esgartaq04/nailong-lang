// `get` and `put` are values like the other built-ins, and can be hidden.
nailong put(a) {
    "mine"
}

nailong main() {
    print(get)   // expect: <nailong get>
    print(put)   // expect: <nailong put>
    print(put(1))   // expect: mine
    let fetch = get
    print(fetch(%{1 => 2}, 1))   // expect: 2
    let f = nailong() { 1 }
    let m = %{"f" => f, "g" => get}
    print(m)   // expect: %{"f" => <nailong>, "g" => <nailong get>}
    print(get(m, "f")())   // expect: 1
    let get = 3
    print(get)   // expect: 3
}
