nailong apply(f) { f(1) }

nailong main() {
    print(apply(
        nailong(
            x
        ) {
            let y = x
            (y
            + 1)
        }
    ))                  // expect: 2
}
