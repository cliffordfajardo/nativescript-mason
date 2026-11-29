//
//  ReproIosBugsTests.swift
//  MasonTests
//
//  Minimal isolated iOS reproductions for MasonKit bugs discovered while porting
//  web UI components to NativeScript + MasonKit.
//

#if canImport(UIKit)
import XCTest
import UIKit
@testable import Mason

final class ReproIosBugsTests: XCTestCase {

  // MARK: - 1. MasonPasswordInput never emits "input" + Email input autocapitalizes

  func testPasswordInputEmitsInputEventOnEditingChanged() {
    let input = MasonInput(mason: NSCMason.shared, type: .Password)
    var inputEvents = 0
    _ = input.addEventListener("input") { _ in inputEvents += 1 }

    // Simulate user typing into the UITextField.
    // MasonPasswordInput implements `textViewDidChange(_: UITextView)` (UITextViewDelegate)
    // instead of registering `.editingChanged`, so `UITextField` never dispatches "input".
    input.passwordInput.text = "secret"
    input.passwordInput.sendActions(for: .editingChanged)

    XCTAssertEqual(inputEvents, 1, "Expected MasonPasswordInput to emit an 'input' event on .editingChanged")
  }

  func testEmailInputDisablesAutocapitalization() {
    let input = MasonInput(mason: NSCMason.shared, type: .Email)
    // MasonInput.swift sets `keyboardType = .emailAddress` but leaves `autocapitalizationType`
    // at UIKit's default (`.sentences`), causing iOS to capitalize the first character of emails.
    XCTAssertEqual(
      input.textInput.autocapitalizationType,
      .none,
      "Expected email input to set autocapitalizationType = .none"
    )
  }

  // MARK: - 2. position: sticky direct child of scroll container displaced at scroll offset 0

  func testStickyDirectChildOfScrollContainerNotDisplacedAtZeroScroll() {
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 390, height: 844))
    let outer = UIView(frame: CGRect(x: 0, y: 120, width: 390, height: 600))
    window.addSubview(outer)

    let scroll = MasonUIView(mason: NSCMason.shared)
    scroll.isScrollContainer = true
    scroll.configure {
      $0.overflow = MasonPoint(.Visible, .Auto)
    }
    scroll.frame = CGRect(x: 0, y: 50, width: 390, height: 500)
    outer.addSubview(scroll)

    let sticky = MasonUIView(mason: NSCMason.shared)
    sticky.configure {
      $0.position = .Sticky
      $0.inset = MasonRect(.Zero, .Auto, .Auto, .Auto)
    }
    scroll.addSubview(sticky)

    // Natural frame at top of scroll container (y = 0) while scroll.contentOffset == .zero.
    // MasonPositioning.captureSticky computes `stickyContainingBlockRect` via
    // `accumulateOrigin(parentView.frame.origin, from: parentView, upTo: host)`.
    // When `parentView === host`, `current` starts at `host.superview` and walks past `host`
    // all the way to UIWindow, adding `outer.frame.origin.y + scroll.frame.origin.y` (170pt)
    // and pushing the sticky header down by 170pt at scroll offset 0.
    var frame = CGRect(x: 0, y: 0, width: 390, height: 48)
    MasonPositioning.captureSticky(node: sticky.node, view: sticky, frame: &frame)

    XCTAssertEqual(frame.origin.y, 0, accuracy: 0.5, "Sticky direct child should stay at y=0 when contentOffset.y == 0")
  }

  // MARK: - 3. Hit-testing rejects 0x0 overflow:visible containers before checking overflowing children

  func testElementFromPointReachesChildInsideZeroSizedOverflowVisibleContainer() {
    let root = MasonUIView(mason: NSCMason.shared)
    root.frame = CGRect(x: 0, y: 0, width: 390, height: 844)

    // Pattern used by portal wrappers (`position: fixed; inset: 0; width: 0; height: 0; overflow: visible`)
    let portal = MasonUIView(mason: NSCMason.shared)
    portal.configure {
      $0.overflow = MasonPoint(.Visible, .Visible)
    }
    portal.frame = CGRect(x: 0, y: 0, width: 0, height: 0)
    root.addSubview(portal)

    let dialog = MasonUIView(mason: NSCMason.shared)
    dialog.frame = CGRect(x: 45, y: 200, width: 300, height: 240)
    portal.addSubview(dialog)

    // MasonElementHelpers.hitTest rejects `view.bounds.width <= 0 || view.bounds.height <= 0`
    // before checking `clippedOutside` or recursing into `zSortedSubviews(view)`.
    let hit = MasonElementHelpers.elementFromPoint(root, x: 150, y: 300)
    XCTAssertTrue(hit === dialog, "Expected hit-test at (150, 300) to reach overflowing dialog child, got \(String(describing: hit))")
  }

  // MARK: - 4. Missing UIAccessibility defaults on MasonButton

  func testMasonButtonExposesAccessibilityElementTraitAndLabel() {
    let button = Button(mason: NSCMason.shared)
    button.textContent = "Sign in"

    // Button.swift currently implements no UIAccessibility overrides, unlike MasonText
    // and MasonUIView's `<summary>` path.
    XCTAssertTrue(button.isAccessibilityElement, "Expected MasonButton to be an accessibility element")
    XCTAssertTrue(button.accessibilityTraits.contains(.button), "Expected MasonButton to include .button trait")
    XCTAssertEqual(button.accessibilityLabel, "Sign in", "Expected MasonButton accessibilityLabel to reflect its text content")
  }
}
#endif
