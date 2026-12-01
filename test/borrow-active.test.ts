import { describe, expect, test } from "bun:test"
import { parseExtensionCommand } from "../src/agent-relay/protocol"
import { AUTO_APPROVE_BORROW_KEY, autoApproveBorrow } from "../src/shared/protocol"

describe("borrow active protocol and defaults", () => {
  test("autoApproveBorrow defaults to off and only accepts on", () => {
    expect(AUTO_APPROVE_BORROW_KEY).toBe("autoApproveBorrow")
    expect(autoApproveBorrow(undefined)).toBe("off")
    expect(autoApproveBorrow("anything")).toBe("off")
    expect(autoApproveBorrow(true)).toBe("off")
    expect(autoApproveBorrow("on")).toBe("on")
  })

  test("parseExtensionCommand accepts tabs.borrowActive", () => {
    const cmd = parseExtensionCommand({
      id: 1,
      method: "tabs.borrowActive",
      params: { reason: "test" },
    })
    expect(cmd.id).toBe(1)
    expect(cmd.method).toBe("tabs.borrowActive")
    expect(cmd.params).toEqual({ reason: "test" })
  })
})
