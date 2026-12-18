// @vitest-environment jsdom
/**
 * **말미 필러(`.dg-fill`).** 말미 `1fr` 트랙을 점유하는 빈 상자다. 최종 셀이 그 트랙까지 점유하던
 * 구 구조는 받는 앱의 `width: max-content` 에서 행 폭을 폭주시켰다.
 *
 * 필러는 열이 아니다 — 접근성 트리에서 제외되고, 최종 열의 색 변수를 계승하며, 열이 변경되면 새 최종 열을
 * 추종한다. 본문 필러를 클릭해도 행 상세가 개방되어야 한다(`.dg-row` 로 버블).
 */
import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { nextTick } from "vue";
import GridTable from "./GridTable.vue";
import type { LaidOutColumn } from "../composables/useColumnLayout";
import {
  provideErrors,
  provideGridSource,
  provideMessages,
  provideStoragePrefix,
  type GridSource,
} from "../lib/inject";

vi.mock("../lib/colWidth", async () => {
  const { ref } = await import("vue");
  return { fontEpoch: ref(0), headerWidthRem: () => 8, autoWidthRem: () => 8 };
});

provideStoragePrefix("test");
provideMessages({ t: (k) => k, tn: (k) => k, formatNumber: String, formatDateTime: String });
provideErrors({ recognize: () => undefined, format: String });
provideGridSource({
  limits: () => ({ blankToken: "(blank)", maxValues: 1000, maxPage: 500 }),
  queryRows: () => Promise.reject(new Error("unused")),
  columnValues: () => Promise.reject(new Error("unused")),
  printRows: () => Promise.reject(new Error("unused")),
  printEnabled: () => false,
} as GridSource);

beforeEach(() => localStorage.clear());

/**
 * 원형에 교체한 `showModal` 을 원상으로 복원한다. 미복원 시 동일 파일의 후속 시험이 가짜를 수령한다.
 * jsdom 은 `showModal` 을 구현하지 않으므로 원상은 **속성 부재**일 수 있다 — 그때는 값을 대입하지 않고 삭제한다.
 */
const originalShowModal = Object.getOwnPropertyDescriptor(HTMLDialogElement.prototype, "showModal");
afterEach(() => {
  if (originalShowModal) {
    Object.defineProperty(HTMLDialogElement.prototype, "showModal", originalShowModal);
  } else {
    delete (HTMLDialogElement.prototype as Partial<HTMLDialogElement>).showModal;
  }
});

function col(key: string, i: number, extra: Partial<LaidOutColumn> = {}): LaidOutColumn {
  return {
    key,
    label: key,
    kind: "text",
    sortable: true,
    filterable: true,
    srcIndex: i,
    width: 8,
    ...extra,
  } as unknown as LaidOutColumn;
}

function mountTable(columns: LaidOutColumn[], rows: unknown[][] = [["x", "y", "z"]]) {
  return mount(GridTable, {
    props: {
      columns,
      rows: rows as never,
      sorts: [],
      filterText: {},
      filterValues: {},
      detailColumns: [],
      pinnedKeys: [],
      loadValues: async () => ({ values: [], more: false, elapsedMs: 0 }) as never,
    },
    attachTo: document.body,
  });
}

const ROWS = [".dg-head", ".dg-filters", ".dg-row"] as const;

test("each header, filter and body row ends with exactly one aria-hidden filler", () => {
  const w = mountTable([col("a", 0), col("b", 1), col("c", 2)]);
  for (const sel of ROWS) {
    const row = w.element.querySelector(sel)!;
    expect(row.querySelectorAll(":scope > .dg-fill")).toHaveLength(1);
    const last = row.lastElementChild!;
    expect(last.classList.contains("dg-fill")).toBe(true);
    expect(last.getAttribute("aria-hidden")).toBe("true");
    expect(last.hasAttribute("role")).toBe(false);
    expect(last.hasAttribute("tabindex")).toBe(false);
  }
  w.unmount();
});

test("the filler inherits the last column's colour variables", () => {
  const vars = { "--tint": "red" };
  const w = mountTable([col("a", 0), col("b", 1), col("c", 2, { headerVars: vars, cellVars: vars })]);
  const attrs = { ".dg-head": "data-hvars", ".dg-filters": "data-fvars", ".dg-row": "data-cvars" };
  for (const sel of ROWS) {
    const fill = w.element.querySelector(`${sel} > .dg-fill`) as HTMLElement;
    expect(fill.hasAttribute(attrs[sel])).toBe(true);
    expect(fill.style.getPropertyValue("--tint")).toBe("red");
  }
  w.unmount();
});

test("the filler carries no colour attributes when the last column has none", () => {
  const w = mountTable([col("a", 0, { headerVars: { "--tint": "red" } }), col("b", 1), col("c", 2)]);
  for (const sel of ROWS) {
    const fill = w.element.querySelector(`${sel} > .dg-fill`) as HTMLElement;
    expect(fill.hasAttribute("data-hvars")).toBe(false);
    expect(fill.hasAttribute("data-fvars")).toBe(false);
    expect(fill.hasAttribute("data-cvars")).toBe(false);
    expect(fill.getAttribute("style")).toBeNull();
  }
  w.unmount();
});

test("the filler follows the new last column when the order changes", async () => {
  const a = col("a", 0, { headerVars: { "--tint": "red" }, cellVars: { "--tint": "red" } });
  const b = col("b", 1, { headerVars: { "--tint": "blue" }, cellVars: { "--tint": "blue" } });
  const w = mountTable([a, b]);
  const fill = () => w.element.querySelector(".dg-head > .dg-fill") as HTMLElement;
  expect(fill().style.getPropertyValue("--tint")).toBe("blue");
  await w.setProps({ columns: [b, a] });
  await nextTick();
  expect(fill().style.getPropertyValue("--tint")).toBe("red");
  w.unmount();
});

test("no columns still mounts without throwing", () => {
  const w = mountTable([], []);
  for (const sel of [".dg-head", ".dg-filters"]) {
    expect(w.element.querySelectorAll(`${sel} > .dg-fill`)).toHaveLength(1);
  }
  w.unmount();
});

test("clicking the body filler opens the row detail", async () => {
  // jsdom 은 `<dialog>` 의 `showModal` 을 구현하지 않는다. 호출 여부만 판정한다.
  // 원형을 교체하므로 종료 후 복원한다(상단 `afterEach`).
  const showModal = vi.fn();
  HTMLDialogElement.prototype.showModal = showModal;
  const w = mountTable([col("a", 0), col("b", 1), col("c", 2)]);
  (w.element.querySelector(".dg-row > .dg-fill") as HTMLElement).click();
  await nextTick();
  await nextTick();
  expect(showModal).toHaveBeenCalledTimes(1);
  w.unmount();
});
