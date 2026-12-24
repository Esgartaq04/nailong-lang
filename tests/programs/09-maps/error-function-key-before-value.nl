nailong main() {
    let m = %{print => 1 / 0}   // expect error: 2:15: type error
}
