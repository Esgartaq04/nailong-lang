nailong make() {
    nailong() { 1 }
}

nailong main() {
    let f = nailong() { 1 }
    print(f)                    // expect: <nailong>
    print(str(f))               // expect: <nailong>
    print(nailong(x) { x })     // expect: <nailong>
    print(make())               // expect: <nailong>
    print(f())                  // expect: 1
}
