nailong apply(f, x) { f(x) }

nailong main() {
    print(apply(nailong(x) {
        print(x)    // expect: 10
        let y = x + 1
        y * 2
    }, 10))         // expect: 22
}
