nailong f() {
    1
}

nailong main() {
    let m = %{"a" => f, "b" => 2}
    print(put(m, "a", 1))   // expect: %{"a" => 1, "b" => 2}
    print(put(m, "a", nailong() { 2 }))   // expect: %{"a" => <nailong>, "b" => 2}
    print(m)   // expect: %{"a" => <nailong f>, "b" => 2}
}
