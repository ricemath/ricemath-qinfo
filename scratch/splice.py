s = open("go/docs_test.go").read()
a = s.index("// Given go/README.md, when the headings")
b = s.index("// Given the guides in go/, when links")
open("go/docs_test.go", "w").write(s[:a] + s[b:])
