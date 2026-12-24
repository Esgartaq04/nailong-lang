nailong main() {
    let again = nailong(n) { again(n + 1) }   // expect error: 2:30: undefined name
    print(again(1))
}
