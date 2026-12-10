// @vitest-environment jsdom
import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import SchemaBrowser from "../../src/components/SchemaBrowser.vue";
import { countTableRows } from "../../src/services/database";

vi.mock("../../src/services/database", () => ({ countTableRows: vi.fn() }));

describe("SchemaBrowser", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.mocked(countTableRows).mockResolvedValue("0");
  });

  it("keeps indexes out of the database-wide object browser", () => {
    const wrapper = mount(SchemaBrowser, {
      props: {
        connectionId: 1,
        schema: {
          tables: [{ name: "users", tableName: "users", sql: null }],
          views: [],
          indexes: [{ name: "users_email", tableName: "users", sql: null }],
          triggers: [],
        },
      },
    });

    expect(wrapper.text()).toContain("users");
    expect(wrapper.text()).not.toContain("users_email");
    expect(wrapper.text()).not.toContain("Indexes");
  });

  it("displays row counts for each table and reloads them after changes", async () => {
    vi.mocked(countTableRows).mockResolvedValueOnce("2").mockResolvedValueOnce("0");
    const wrapper = mount(SchemaBrowser, {
      props: {
        connectionId: 7,
        countRevision: 0,
        schema: {
          tables: [
            { name: 'user"data', tableName: 'user"data', sql: null },
            { name: "empty", tableName: "empty", sql: null },
          ],
          views: [], indexes: [], triggers: [],
        },
      },
    });
    await flushPromises();

    expect(countTableRows).toHaveBeenCalledWith({ connectionId: 7, tableName: 'user"data' });
    expect(wrapper.find('[aria-label="2 rows"]').exists()).toBe(true);
    expect(wrapper.find('[aria-label="0 rows"]').exists()).toBe(true);

    await wrapper.setProps({ countRevision: 1 });
    await flushPromises();
    expect(countTableRows).toHaveBeenCalledTimes(4);
    expect(wrapper.find('[aria-label="2 rows"]').exists()).toBe(false);
  });

  it("continues counting other tables if one count fails", async () => {
    vi.mocked(countTableRows).mockRejectedValueOnce(new Error("unavailable"));
    const wrapper = mount(SchemaBrowser, {
      props: {
        connectionId: 1,
        schema: {
          tables: [
            { name: "unavailable", tableName: "unavailable", sql: null },
            { name: "available", tableName: "available", sql: null },
          ],
          views: [], indexes: [], triggers: [],
        },
      },
    });
    await flushPromises();
    expect(wrapper.find('[aria-label="0 rows"]').exists()).toBe(true);
    expect(countTableRows).toHaveBeenCalledTimes(2);
  });

  it("ignores a count that finishes after switching databases", async () => {
    let finishFirst!: (value: string) => void;
    vi.mocked(countTableRows).mockImplementationOnce(
      () => new Promise<string>((resolve) => { finishFirst = resolve; }),
    );
    const schema = {
      tables: [{ name: "items", tableName: "items", sql: null }],
      views: [], indexes: [], triggers: [],
    };
    const wrapper = mount(SchemaBrowser, { props: { connectionId: 1, schema } });
    await wrapper.setProps({ connectionId: 2 });
    await flushPromises();
    finishFirst("99");
    await flushPromises();
    expect(wrapper.find('[aria-label="0 rows"]').exists()).toBe(true);
    expect(wrapper.find('[aria-label="99 rows"]').exists()).toBe(false);
  });
});
