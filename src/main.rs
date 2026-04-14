/*
앱을 종료할 때, 완전 종료인지 재시작인지 선택할 수 있다.
예를들어 언어파일, 설정파일, 그래픽 설정 등을 불러와야하는 앱이 있다고 할 때,
언어를 변경하거나 그래픽 설정을 바꿔서 앱을 재시작 해야할 수도 있다.
아래 구조처럼 앱 전체를 종료 옵션에 따라 재시작하도록 만들 수 있다.
*/

/// 프로세스 종료 옵션
#[derive(PartialEq, Eq)]
pub enum ExitOption {
    /// 종료
    Terminate,

    /// 재시작
    Restart,
}

fn main() {
    loop {
        let exit_option = app();
        if exit_option == ExitOption::Terminate {
            break;
        }
    }
}

fn app() -> ExitOption {
    todo!()
}
