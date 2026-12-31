//! Health alerts shown on the dashboard. Recomputed in the background every
//! minute (disk listing forks blkid, so never on every page poll).

use std::path::Path;

use serde::Serialize;

use crate::{netcfg, storage, AppState};

#[derive(Serialize, Clone, Debug)]
pub struct Alert {
    /// "crit", "warn" or "info"
    pub level: &'static str,
    pub title: String,
    pub detail: String,
    /// Dashboard page to fix it ("storage", "system"...).
    pub page: &'static str,
}

fn a(level: &'static str, page: &'static str, title: impl Into<String>, detail: impl Into<String>) -> Alert {
    Alert { level, title: title.into(), detail: detail.into(), page }
}

pub fn compute(st: &AppState) -> Vec<Alert> {
    let cfg = &st.cfg;
    let mut out = Vec::new();
    let snap = st.monitor.snapshot();

    if let Some(t) = snap.temp_c {
        if t >= 80.0 {
            out.push(a(
                "crit",
                "overview",
                crate::msg!("alert.cpu_throttled", "CPU quá nóng: {temp} °C", temp = format!("{t:.0}")),
                crate::msg!("alert.cpu_throttled.detail", "CPU đang bị hạ xung. Hãy gắn tản nhiệt hoặc quạt."),
            ));
        } else if t >= 72.0 {
            out.push(a(
                "warn",
                "overview",
                crate::msg!("alert.cpu_hot", "CPU nóng: {temp} °C", temp = format!("{t:.0}")),
                crate::msg!("alert.cpu_hot.detail", "Gần ngưỡng hạ xung 80 °C."),
            ));
        }
    }
    // Raspberry Pi firmware logs under-voltage; it makes USB disks drop out.
    let log = std::fs::read_to_string(&cfg.log_file).unwrap_or_default();
    let under = log.matches("Undervoltage detected").count();
    if under > 0 {
        out.push(a(
            "warn",
            "overview",
            crate::msg!("alert.undervoltage", "Nguồn điện yếu ({count} lần sụt áp)", count = under),
            crate::msg!("alert.undervoltage.detail", "Ổ USB có thể bị ngắt kết nối. Dùng adapter 5V/2.5A chất lượng tốt, cáp ngắn, hoặc cắm ổ qua hub USB có nguồn riêng."),
        ));
    }
    if snap.mem_total > 0 && snap.mem_available * 10 < snap.mem_total {
        out.push(a(
            "warn",
            "system",
            crate::msg!("alert.low_ram", "RAM sắp hết"),
            crate::msg!("alert.low_ram.detail", "Còn dưới 10% RAM khả dụng."),
        ));
    }

    let disks = storage::list(cfg);
    let mut data_mounted = 0;
    for d in &disks {
        for p in &d.partitions {
            let (Some(mp), Some(total), Some(used)) = (&p.mountpoint, p.total_bytes, p.used_bytes) else { continue };
            if !d.system {
                data_mounted += 1;
            }
            if total == 0 {
                continue;
            }
            let pct = used * 100 / total;
            if pct >= 97 {
                out.push(a(
                    "crit",
                    "storage",
                    crate::msg!("alert.disk_full", "{path} gần đầy ({pct}%)", path = mp, pct = pct),
                    crate::msg!("alert.disk_full.detail", "Ghi file có thể thất bại. Hãy dọn bớt dữ liệu hoặc thùng rác."),
                ));
            } else if pct >= 90 {
                out.push(a(
                    "warn",
                    "storage",
                    crate::msg!("alert.disk_filling", "{path} đã dùng {pct}%", path = mp, pct = pct),
                    crate::msg!("alert.disk_filling.detail", "Nên dọn bớt dữ liệu."),
                ));
            }
        }
    }
    if data_mounted == 0 {
        out.push(a(
            "info",
            "storage",
            crate::msg!("alert.no_disk", "Chưa có ổ dữ liệu"),
            crate::msg!("alert.no_disk.detail", "Cắm ổ USB rồi vào Ổ đĩa để mount hoặc khởi tạo."),
        ));
    }

    for s in st.smart.lock().unwrap().values() {
        if s.passed == Some(false) {
            out.push(a(
                "crit",
                "storage",
                crate::msg!("alert.smart_failed", "SMART: ổ {disk} báo lỗi", disk = s.disk),
                crate::msg!("alert.smart_failed.detail", "Ổ có thể sắp hỏng — hãy sao lưu dữ liệu ngay."),
            ));
        }
        let bad = s.reallocated.unwrap_or(0) + s.pending.unwrap_or(0) + s.uncorrectable.unwrap_or(0);
        if bad > 0 {
            out.push(a(
                "warn",
                "storage",
                crate::msg!("alert.bad_sectors", "SMART: ổ {disk} có {count} sector lỗi", disk = s.disk, count = bad),
                crate::msg!("alert.bad_sectors.detail", "Theo dõi thêm và chuẩn bị thay ổ."),
            ));
        }
        if s.temperature_c.unwrap_or(0) >= 55 {
            out.push(a(
                "warn",
                "storage",
                crate::msg!("alert.disk_hot", "Ổ {disk} nóng: {temp} °C", disk = s.disk, temp = s.temperature_c.unwrap_or(0)),
                crate::msg!("alert.disk_hot.detail", "Hãy để ổ nơi thoáng."),
            ));
        }
    }

    let settings = st.settings.lock().unwrap().clone();
    if !settings.https {
        out.push(a(
            "warn",
            "system",
            crate::msg!("alert.no_https", "HTTPS đang tắt"),
            crate::msg!("alert.no_https.detail", "Mật khẩu được gửi không mã hóa trong mạng LAN."),
        ));
    }
    if !netcfg::load_fw(cfg).enabled {
        out.push(a(
            "info",
            "network",
            crate::msg!("alert.no_firewall", "Firewall đang tắt"),
            crate::msg!("alert.no_firewall.detail", "Bật để chỉ cho phép mạng nội bộ truy cập."),
        ));
    }
    if let Some(p) = st.pending.lock().unwrap().as_ref() {
        out.push(a(
            "warn",
            "network",
            crate::msg!("alert.net_pending", "Thay đổi mạng đang chờ xác nhận"),
            crate::msg!("alert.net_pending.detail", "Sẽ tự hoàn tác nếu chưa xác nhận ({kind}).", kind = p.kind),
        ));
    }
    if !cfg.dry_run && !storage::is_mountpoint(&cfg.state_dir) && Path::new("/proc/cmdline").exists() {
        out.push(a(
            "warn",
            "system",
            crate::msg!("alert.volatile_state", "Cấu hình không được lưu bền"),
            crate::msg!("alert.volatile_state.detail", "{path} không phải phân vùng riêng.", path = cfg.state_dir.display()),
        ));
    }
    let up = crate::update::status(cfg);
    if up.trying.is_some() {
        out.push(a(
            "info",
            "system",
            crate::msg!("alert.update_trial", "Đang chạy thử bản cập nhật"),
            crate::msg!("alert.update_trial.detail", "Hệ thống sẽ tự xác nhận nếu chạy ổn định."),
        ));
    }
    out.sort_by_key(|x| match x.level {
        "crit" => 0,
        "warn" => 1,
        _ => 2,
    });
    out
}
