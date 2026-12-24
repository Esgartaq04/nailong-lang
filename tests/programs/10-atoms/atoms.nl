nailong main() {
    print(:ok)   // expect: :ok
    print(str(:not_found_2) + "!")   // expect: :not_found_2!
    print([:ok, (:error, "why")])   // expect: [:ok, (:error, "why")]

    print(:ok == :ok)   // expect: true
    print(:ok != :ok)   // expect: false
    print(:ok == :no)   // expect: false
    print(:a == "a")   // expect: false

    let m = %{"a" => 1, :a => 2, 100 => 3, true => 4}
    print(m)   // expect: %{true => 4, 100 => 3, :a => 2, "a" => 1}
    print(get(m, :a))   // expect: 2
    print(get(m, "a"))   // expect: 1
    print(put(%{"" => 1, -1 => 2}, :z, 3))   // expect: %{-1 => 2, :z => 3, "" => 1}
    print(%{:b => 1, :a => 2, :B => 3})   // expect: %{:B => 3, :a => 2, :b => 1}
}
