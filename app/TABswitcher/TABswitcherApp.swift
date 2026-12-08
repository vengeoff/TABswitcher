import SwiftUI

@main
struct TABswitcherApp: App {
    @State private var model = AppModel()

    var body: some Scene {
        MenuBarExtra {
            MenuBarView().environment(model)
        } label: {
            MenuBarLabel().environment(model)
        }
        .menuBarExtraStyle(.window)

        Settings {
            SettingsView().environment(model)
        }

        Window("Разрешения TABswitcher", id: "onboarding") {
            OnboardingView().environment(model)
        }
        .windowResizability(.contentSize)
    }
}

/// The menu bar icon. It is the only view rendered at launch, so it opens onboarding.
struct MenuBarLabel: View {
    @Environment(AppModel.self) private var model
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Image(systemName: model.symbol)
            .accessibilityLabel(model.statusText)
            .task {
                if !model.running {
                    openWindow(id: "onboarding")
                    NSApp.activate()
                }
            }
    }
}
