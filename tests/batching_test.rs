use batchwise::windowed_batch::WindowedBatch;

#[test]
fn test_window_size() {
    let mut wb = WindowedBatch::new(3);
    wb.add_item(1);
    wb.add_item(2);
    wb.add_item(3);
    wb.add_item(4);
    assert_eq!(wb.window_size(), 2);
}
