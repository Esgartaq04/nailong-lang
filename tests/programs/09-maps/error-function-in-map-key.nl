nailong f() {
    1
}

nailong main() {
    print("before")   // expect: before
    let m = %{%{1 => [f]} => 2}   // expect error: 7:15: type error
}
