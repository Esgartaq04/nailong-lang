// expect error: too much recursion
nailong id(x) { x }

nailong f(n) {
    if n > 0 {
        if true {
            false or true and 0 == id(1 * (id(f(n + 1)) + 1))
        }
    }
}

nailong main() {
    f(1)
}
