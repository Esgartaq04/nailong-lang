// Newlines are ignored inside `%{` and after `=>`, but count in a block inside.
nailong double(n) {
    n * 2
}

nailong main() {
    let m = %{
        1
        =>
        double
        (2),
        2 => 5
        -1,
        3 => if true {
            let a = 10
            a % 3
        } else { 0 }
    }
    print(m)   // expect: %{1 => 4, 2 => 4, 3 => 1}
    print(len(%{
    }))   // expect: 0
    print(%{%{} => %{}})   // expect: %{%{} => %{}}
}
