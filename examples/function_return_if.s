program FunctionReturnIfTest

function choose(x) {
    if (x == 1) {
        return 42
    }

    return 99
}

function main() {
    let result = choose(1)
    print(result)
}
