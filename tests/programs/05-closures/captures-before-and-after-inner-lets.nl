// A name read where the body has not bound it comes from outside.
nailong main() {
    let x = 1
    let f = nailong() {
        let before = x
        let x = 2
        before * 10 + x
    }
    print(f())          // expect: 12
    let g = nailong(flag) {
        if flag {
            let x = 3
            print(x)
        }
        x
    }
    print(g(true))      // expect: 3
                        // expect: 1
    let h = nailong() {
        let x = x + 5
        x
    }
    print(h())          // expect: 6
}
