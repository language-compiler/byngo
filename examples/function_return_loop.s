program FunctionReturnLoopTest

function find(x) {
    let i = 0

    while i < 10 {
        if i == x {
            return i
        }

        i = i + 1
    }

    return -1
}

function main() {
    let result = find(5)
    print(result)
}
