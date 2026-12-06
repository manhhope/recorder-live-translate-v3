//! Tien trinh helper doc lap (dung trong test va khi can chay roi khoi app). App chinh khong dong goi tep nay:
//! no chay lai chinh no voi co `--rlt-docs-helper` (xem `rlt_docs::helper`).

#[global_allocator]
static ALLOC: rlt_docs::helper::CapAlloc = rlt_docs::helper::CapAlloc;

fn main() {
    rlt_docs::helper::run_helper_main()
}
