import SwiftUI

struct SettingsView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        TabView {
            GeneralView().tabItem { Label("Основные", systemImage: "gearshape") }
            HotkeysView().tabItem { Label("Хоткеи", systemImage: "command") }
            needsCore(ExceptionsView()).tabItem { Label("Исключения", systemImage: "text.badge.xmark") }
            needsCore(AutoreplaceView()).tabItem { Label("Автозамена", systemImage: "arrow.left.arrow.right") }
            needsCore(LearnedView()).tabItem { Label("Обучение", systemImage: "character.book.closed") }
            AppsView().tabItem { Label("Приложения", systemImage: "app.badge") }
            needsCore(ImportExportView()).tabItem { Label("Импорт и экспорт", systemImage: "square.and.arrow.down") }
            AboutView().tabItem { Label("О программе", systemImage: "info.circle") }
        }
        .frame(width: 760, height: 480)
    }

    /// The word lists live in the running core.
    @ViewBuilder private func needsCore(_ content: some View) -> some View {
        if model.running {
            content
        } else {
            ContentUnavailableView(
                "TABswitcher не запущен", systemImage: "pause.rectangle",
                description: Text("Списки можно редактировать после того, как выданы разрешения.")
            )
        }
    }
}
