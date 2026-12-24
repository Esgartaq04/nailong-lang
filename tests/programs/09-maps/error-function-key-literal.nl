nailong f() {
    1
}

nailong main() {
    print("before")   // expect: before
    let m = %{f => 1}   // expect error: 7:15: type error
}
