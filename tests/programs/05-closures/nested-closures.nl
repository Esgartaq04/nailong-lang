// A closure inside a closure reaches through it, with the values from when
// each was made.
nailong make(a) {
    nailong(b) {
        let c = b * 10
        nailong(d) { a + b + c + d }
    }
}

nailong main() {
    print(make(1000)(2)(300))       // expect: 1322
    let x = "first"
    let outer = nailong() {
        nailong() { x }
    }
    let x = "second"
    print(outer()())                // expect: first
    print(nailong(x) { x }(3))      // expect: 3
}
