// A `(` on a new line starts a new statement, not a call.
nailong show() { "called" }

nailong main() {
    let f = show
    (print(1))         // expect: 1
    print(f)           // expect: <nailong show>
    let result = f()
    (result)
    print(result)      // expect: called
}
