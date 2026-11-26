HƯỚNG DẪN TỰ ĐỘNG XUẤT FILE .APK BẰNG GITHUB ACTIONS (MIỄN PHÍ 100%, KHÔNG CẦN CÀI ANDROID STUDIO)

Gói này chứa toàn bộ mã nguồn Rust osu! Mobile (hỗ trợ cảm ứng đa điểm, Slider, 3 độ khó,
chấm điểm 300/100/50/MISS, Accuracy, Grade SS-D và FPS không giới hạn).

--- CÁCH LẤY FILE .APK CÀI LÊN ĐIỆN THOẠI ANDROID ---

Bước 1: Giải nén file rust_osu_android.zip ra một thư mục trên máy.

Bước 2: Tạo một Repository (kho lưu trữ) mới trên GitHub (để Public hoặc Private đều được).

Bước 3: Đẩy toàn bộ các file bên trong thư mục rust_osu_android lên GitHub:
  - Lưu ý QUAN TRỌNG: phải có cả thư mục ẩn `.github/workflows/build-apk.yml` cùng với `Cargo.toml` và `src/main.rs`.
  - Nếu dùng lệnh Git trên máy tính:
      cd rust_osu_android
      git init
      git add .
      git commit -m "Init Rust Osu Android"
      git branch -M main
      git remote add origin https://github.com/<TEN-CUA-BAN>/<TEN-REPO>.git
      git push -u origin main

Bước 4: Tải file .APK đã biên dịch sẵn:
  - Vào tab "Actions" trên trang GitHub repository của bạn.
  - Đợi tiến trình "Build Rust Osu! Android APK" chạy xong (khoảng 3 - 5 phút, hiện dấu tích xanh).
  - Bấm vào lần chạy đó -> kéo xuống mục "Artifacts" -> bấm tải "Rust-Osu-Android-APK".
  - Giải nén file vừa tải sẽ thấy file .apk -> chép vào điện thoại Android và cài đặt trực tiếp!

--- CHẠY THỬ TRÊN MÁY TÍNH WINDOWS ---
Nếu muốn chơi thử ngay trên PC bằng chuột + phím Z/X:
  cargo run --release
