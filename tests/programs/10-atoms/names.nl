nailong main() {
    let a = 1
    // Keywords and `_` are words too.
    print([:if, :else, :let, :nailong, :nil, :true, :false, :and, :or, :not])   // expect: [:if, :else, :let, :nailong, :nil, :true, :false, :and, :or, :not]
    print([:match, :baobaolong, :xiao, :qi, :_, :_1, :A])   // expect: [:match, :baobaolong, :xiao, :qi, :_, :_1, :A]
    print(:nil == nil)   // expect: false
    print(:true == true)   // expect: false
    // An atom is not the variable of the same name.
    let f = nailong() { :a }
    print((a, :a, f()))   // expect: (1, :a, :a)

    // Only the whole name counts.
    print(:a == :ab)   // expect: false
    print(:ab == :a)   // expect: false
    print(:a == :A)   // expect: false
    print((:a, [:b]) == (:a, [:b]))   // expect: true
    print([:a] == [:b])   // expect: false
    print(%{:a => 1} == %{:b => 1})   // expect: false
    print(%{:a => 1, :b => 2, :a => 3})   // expect: %{:a => 3, :b => 2}
    print(%{(1, :b) => 1, (1, :a) => 2})   // expect: %{(1, :a) => 2, (1, :b) => 1}
    print(:ok == print)   // expect: false

    print(if :a == :a { :yes } else { :no })   // expect: :yes
    print([:a
        | [:b]])   // expect: [:a, :b]
}
