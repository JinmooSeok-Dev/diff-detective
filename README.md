# diff-detective

## 개요

CLI 기반 "다른 점 찾기" 게임. 프로그래머가 터미널에서 소스코드/로그/메트릭을 볼 때 이상한 점을 빠르게 감지하는 관찰력 훈련 도구.

좌우 분할된 패널에서 원본과 변형된 콘텐츠를 비교하고, 차이가 있는 줄을 마킹하여 제출한다.

## 목표

- 코드 리뷰/장애 대응 시 미묘한 차이/이상을 빠르게 포착하는 능력 향상
- Exact(문자 일치) / Semantic(로직 동치) 두 가지 비교 모드 제공
- 3가지 콘텐츠 타입: Code, Log, Metric
- 난이도별 훈련 (Easy → Hard), 템플릿 크기에 비례하는 동적 난이도

## 기술 스택

- Rust 1.93+
- ratatui 0.29 (TUI framework)
- crossterm 0.28 (terminal backend)
- serde / serde_json (통계 영속화)
- rand 0.8 (퍼즐 생성)

## 사전조건

- Rust 1.93+ (rustup 권장)
- curl (Rust 설치 시 필요)

Rust가 설치되어 있지 않다면:

```bash
./install-deps.sh
```

## 시작하기

```bash
# 빌드
cargo build --release

# 실행
cargo run

# 또는
./target/release/diff-detective
```

## 조작법

### 메뉴
| 키 | 동작 |
|---|---|
| `j`/`k` (`↑`/`↓`) | 항목 이동 |
| `h`/`l` (`←`/`→`) | 선택 변경 |
| `Enter` / `Space` | 확정 |
| `q` | 종료 |

### 게임
| 키 | 동작 |
|---|---|
| `j`/`k` (`↑`/`↓`) | 커서 이동 |
| `Space` / `Enter` | 줄 마킹/해제 |
| `:` + 숫자 + `Enter` | 줄 번호로 점프 |
| `Tab` | 정답 제출 |
| `q` | 메뉴로 돌아가기 |

### 결과
| 키 | 동작 |
|---|---|
| `n` | 다음 퍼즐 |
| `Enter` / `q` | 메뉴로 |
| `j`/`k` | 스크롤 |

## 콘텐츠 타입

### Code
소스코드 비교 (Python, YAML, Go, Rust, C++). 언어별 4~5개 내장 템플릿.
변이: 값 변경, 연산자 변경, 오타, 공백, 로직 변경, 의미 동치(함정).

### Log
로그 라인 비교. 웹 서버, K8s pod, 에러 스택 트레이스, CI/CD, 분산 시스템 로그.
변이: severity 변경 (INFO→WARN), timestamp 변경, HTTP status code, 수치 변경, 포맷 변경(함정).

### Metric
터미널 메트릭 비교. `top`, `kubectl top`, ASCII 바 차트, 히스토그램, pod 목록, `docker stats`, 네트워크 통계.
변이: 수치 이상, 상태 변경 (Running→Pending), 그래프 바 변경, restart 수 변경, 단위 포맷 변경(함정).

## 비교 모드

| 모드 | 설명 |
|---|---|
| **Exact** | 모든 문자 차이가 "다른 점". 값/연산자/오타/공백 모두 포함 |
| **Semantic** | 로직이 실제로 달라진 것만 "다른 점". 변수명/포맷/주석/단위 표기 변경 등은 함정(trap) |

## 난이도

| 난이도 | 차이 수 범위 | 특성 |
|---|---|---|
| Easy | 1~3 | 명확한 변경, 짧은 템플릿 |
| Medium | 2~5 | 미묘한 변경 포함, 함정 등장 (Semantic) |
| Hard | 4~7 | 매우 미묘 + 함정 다수 |

차이 수는 범위 내에서 랜덤 + 템플릿 줄 수에 비례하여 결정된다.

## 점수 계산

- 정답 1개당 **+100점**
- 오답 1개당 **-50점**
- 시간 보너스: 난이도별 제한 시간(Easy 30s / Medium 60s / Hard 120s)보다 빨리 완료 시 초당 +2점
- 총점은 0 미만이 되지 않음

## 프로젝트 구조

```
src/
├── main.rs                  # 진입점
├── app.rs                   # App 상태 + Elm Architecture 메인 루프
├── tui.rs                   # Terminal 초기화/정리
├── event.rs                 # 키보드 이벤트 → Action 변환
├── action.rs                # Action enum
├── ui/
│   ├── menu.rs              # 메인 메뉴
│   ├── game_view.rs         # 좌우 분할 코드 패널
│   ├── result_view.rs       # 결과 화면
│   └── stats_view.rs        # 통계 화면
├── puzzle/
│   ├── mod.rs               # 핵심 타입 (Puzzle, DiffKind, CompareMode 등)
│   ├── generator.rs         # 퍼즐 생성 오케스트레이터
│   ├── mutation.rs          # 코드 변이 전략
│   └── content/
│       ├── code.rs          # 소스코드 템플릿 (5개 언어)
│       ├── log.rs           # 로그 템플릿 + 변이
│       └── metric.rs        # 메트릭 템플릿 + 변이
└── game/
    ├── state.rs             # 게임 상태 머신
    ├── scoring.rs           # 점수 계산
    ├── difficulty.rs        # 동적 난이도 시스템
    └── stats.rs             # 통계 영속화 (~/.diff-detective/stats.json)
```

## 개발

```bash
# 포맷팅
cargo fmt

# Lint
cargo clippy -- -W clippy::all -D warnings

# 테스트
cargo test
```

Pre-commit hook이 설정되어 있어 commit 시 자동으로 rustfmt → clippy를 실행한다. 테스트는 CI에서 수행한다.

## 테스트 목록 (22개)

| 모듈 | 테스트 | 검증 내용 |
|---|---|---|
| `difficulty` | `easy_short_template` | Easy + 짧은 템플릿 → 범위 내 차이 수 |
| | `hard_long_template` | Hard + 긴 템플릿 → 범위 내 |
| | `never_exceeds_half_lines` | 극단적 짧은 템플릿 → 줄 수 절반 이하 |
| | `range_varies_with_rng` | RNG에 따라 값 변동 |
| `scoring` | `perfect_score` | 전부 정답 → 100% accuracy |
| | `wrong_marks_penalized` | 오답 -50점 페널티 |
| | `missed_diffs` | 놓친 차이 → accuracy 감소 |
| | `time_bonus_applied` | 빠른 완료 → 시간 보너스 |
| | `no_time_bonus_when_slow` | 느린 완료 → 보너스 0 |
| | `semantic_mode_ignores_traps` | Semantic 모드 trap 무시 |
| | `total_score_never_negative` | 총점 0 미만 방지 |
| `stats` | `record_increments_totals` | 기록 누적 |
| | `best_score_tracks_maximum` | 최고 점수 추적 |
| | `average_score_calculation` | 평균 점수 계산 |
| | `overall_accuracy_calculation` | 전체 정답률 |
| | `mode_and_difficulty_tracking` | 모드/난이도별 카운트 |
| | `default_stats_are_zero` | 초기값 0 |
| `generator` | `code_puzzle_has_differences` | Code 퍼즐 생성 + 차이 존재 |
| | `log_puzzle_generates` | Log 퍼즐 생성 |
| | `metric_puzzle_generates` | Metric 퍼즐 생성 |
| | `all_languages_produce_puzzles` | 5개 언어 모두 퍼즐 생성 |
| | `semantic_mode_may_include_traps` | Semantic 모드 trap 포함 |
