#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language { English, Arabic }

impl Language {
    pub fn is_rtl(self) -> bool { matches!(self, Self::Arabic) }
    pub fn toggle(self) -> Self { if self.is_rtl() { Self::English } else { Self::Arabic } }
}

pub fn text(language: Language, key: &str) -> &'static str {
    match (language, key) {
        (Language::English, "app_name") => "Supra HR",
        (Language::Arabic, "app_name") => "سوبرا للموارد البشرية",
        (Language::English, "dashboard") => "Dashboard",
        (Language::Arabic, "dashboard") => "لوحة المعلومات",
        (Language::English, "employees") => "Employees",
        (Language::Arabic, "employees") => "الموظفون",
        (Language::English, "attendance") => "Attendance",
        (Language::Arabic, "attendance") => "الحضور والانصراف",
        (Language::English, "leave") => "Leave",
        (Language::Arabic, "leave") => "الإجازات",
        (Language::English, "payroll") => "Payroll",
        (Language::Arabic, "payroll") => "الرواتب",
        (Language::English, "reports") => "Reports",
        (Language::Arabic, "reports") => "التقارير",
        (Language::English, "settings") => "Settings",
        (Language::Arabic, "settings") => "الإعدادات",
        (Language::English, "welcome") => "Your people, organized.",
        (Language::Arabic, "welcome") => "كل شؤون فريقك في مكان واحد",
        (Language::English, "active_employees") => "Active employees",
        (Language::Arabic, "active_employees") => "الموظفون النشطون",
        (Language::English, "attendance_today") => "Attendance today",
        (Language::Arabic, "attendance_today") => "الحضور اليوم",
        (Language::English, "pending_leave") => "Pending leave requests",
        (Language::Arabic, "pending_leave") => "طلبات الإجازة المعلقة",
        (Language::English, "payroll_month") => "This month payroll",
        (Language::Arabic, "payroll_month") => "رواتب هذا الشهر",
        (Language::English, "quick_actions") => "Quick actions",
        (Language::Arabic, "quick_actions") => "إجراءات سريعة",
        (Language::English, "add_employee") => "Add employee",
        (Language::Arabic, "add_employee") => "إضافة موظف",
        (Language::English, "record_attendance") => "Record attendance",
        (Language::Arabic, "record_attendance") => "تسجيل الحضور",
        (Language::English, "new_payroll") => "Start payroll",
        (Language::Arabic, "new_payroll") => "بدء مسير الرواتب",
        (Language::English, "recent_activity") => "Recent activity",
        (Language::Arabic, "recent_activity") => "النشاط الأخير",
        (Language::English, "today") => "Today",
        (Language::Arabic, "today") => "اليوم",
        (Language::English, "ready_message") => "Your workspace is ready. Add your team to get started.",
        (Language::Arabic, "ready_message") => "مساحة العمل جاهزة. أضف فريقك للبدء.",
        _ => "—",
    }
}
