// Each of the 10,000 calls sits inside two `if`s, operators and arguments.
nailong id(x) { x }

nailong depth(n) {
    if n == 0 { 0 } else {
        if n > 0 {
            let below = 1 * (id(id(depth(n - 1))) + 1)
            below
        } else {
            0
        }
    }
}

nailong main() {
    print(depth(10000))   // expect: 10000
}
