# bash ket-qua.sh <run>: đợi lượt xong, in trạng thái từng việc và các dòng hỏng
G="-R RealDangTan/BlitzBlitz"
for i in $(seq 160); do o=$(gh run view $1 $G --json status,jobs --jq '.status,(.jobs[]|"\(.databaseId) \(.conclusion) \(.name)")'); [ "$(echo "$o"|head -1)" = completed ] && break; sleep 12; done; echo "$o"
for j in $(echo "$o" | awk 'NR>1 && $2!="success" && $2!="skipped"{print $1}'); do echo "=== $(echo "$o" | grep ^$j)"; gh api repos/RealDangTan/BlitzBlitz/actions/jobs/$j/logs | sed -E 's/^\S+Z //; s/\x1b\[[0-9;]*m//g' | grep -vE '^##\[|DeprecationWarning' | grep -E 'HỎNG|hỏng|lỗi|^error|^ +--> |^test .*FAILED|panicked|^Error|TimeoutError|test result: F|left:|right:' | cut -c1-500 | head -40; done
