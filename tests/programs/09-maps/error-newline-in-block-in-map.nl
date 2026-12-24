nailong main() {
    let m = %{1 => if true { 2 3 }}   // expect error: 2:32: unexpected
}
