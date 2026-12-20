# notepad

[keratine](https://github.com/benelog/keratine)(Rattle로 쓴 웹 프레임워크)으로 만든 메모장. JSON API(`/api/notes`)와 한 페이지 화면(`/`)을 한 실행 파일로 서비스한다. 메모는 메모리에만 있어서 프로그램을 끄면 사라진다.

## 만들고 실행하기 (Apple Silicon Mac)
1. 서드파티 Apple Silicon 포트(xymoxy/rattle v0.1.3)를 `~/.local/share/rattle-xymoxy`에 두고, `tools/build-notepad-mac.sh`를 실행한다. 샌드박스(네트워크 차단, 쓰기는 작업 폴더만) 안에서 x86-64 Linux 정적 실행 파일 `work/notepad/notepad`(약 780KB)가 나온다.
2. Docker로 실행한다: `docker run -d --name notepad-test --platform linux/amd64 -p 8080:8080 -v ~/.local/share/rattle-xymoxy/work/notepad:/app:ro alpine /app/notepad` 후 http://localhost:8080 을 연다.
3. 끄기: `docker rm -f notepad-test`.

## API
- `GET /api/notes` 목록(최신순), `POST /api/notes` 추가(`{"title","body"}`, 제목 필수 120자 이하), `GET|PATCH|DELETE /api/notes/{id}`. 끝에 슬래시를 붙이면 404다.
- `GET /health`는 `ok`.

## 한계
- 증명 없는 빌드(`--unproved`)다. keratine이 내세우는 "증명된 HTTP 파서"와 메모리 안전 증명은 이 빌드에 적용되지 않는다. 정식 빌드는 Bazel과 x86-64 Linux 툴체인이 필요하다.
- SQLite는 C 링크가 필요해서 쓰지 못했고 저장소는 메모리다.
- 컴파일러는 서드파티 포트이고 출처는 미확인이다. 실행은 Apple Silicon의 Docker 에뮬레이션(linux/amd64)이다.
- 화면(JS)을 브라우저에서 눌러 본 시험은 하지 않았다. API는 curl로 확인했다.
