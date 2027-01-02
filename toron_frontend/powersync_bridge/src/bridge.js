/**
 * Thin bridge between the Toron Rust/WASM app and the PowerSync web SDK.
 *
 * Every value crossing the boundary is a string (JSON for structured data), so the Rust side
 * parses it into typed records and never handles untyped JavaScript objects. The schema, the SQL
 * and the upload logic all live in Rust: this module only forwards calls.
 */
import { column, PowerSyncDatabase, Schema, SyncStreamConnectionMethod, Table } from '@powersync/web';
import { isWebKitGtk } from './browser.js';

const COLUMN_TYPES = {
  text: column.text,
  integer: column.integer,
  real: column.real,
};

/**
 * Builds a PowerSync schema from its JSON description.
 * @param {string} schemaJson `{"tables":[{"name","local_only","columns":[{"name","type"}]}]}`
 * @returns {Schema} the schema
 */
function buildSchema(schemaJson) {
  const description = JSON.parse(schemaJson);
  const tables = {};
  for (const table of description.tables) {
    const columns = {};
    for (const { name, type } of table.columns) {
      columns[name] = COLUMN_TYPES[type];
    }
    tables[table.name] = new Table(columns, { localOnly: table.local_only });
  }
  return new Schema(tables);
}

/**
 * Converts a CRUD transaction into the JSON shape the Rust uploader expects.
 * @param {import('@powersync/web').CrudTransaction} transaction the pending transaction
 * @returns {string} `[{"id","op","table","data"}]`
 */
function crudToJson(transaction) {
  return JSON.stringify(
    transaction.crud.map((entry) => ({
      id: entry.id,
      op: entry.op,
      table: entry.table,
      data: entry.opData ?? null,
    })),
  );
}

/**
 * Converts the SDK sync status into the JSON shape the Rust side expects.
 * @param {import('@powersync/web').SyncStatus} status the SDK status
 * @returns {string} the status as JSON
 */
function statusToJson(status) {
  return JSON.stringify({
    connected: status.connected,
    connecting: status.connecting,
    uploading: status.dataFlowStatus.uploading ?? false,
    downloading: status.dataFlowStatus.downloading ?? false,
    has_synced: status.hasSynced ?? false,
    upload_error: status.dataFlowStatus.uploadError ? String(status.dataFlowStatus.uploadError.message) : null,
    download_error: status.dataFlowStatus.downloadError ? String(status.dataFlowStatus.downloadError.message) : null,
  });
}

/** A local PowerSync database, exposed to Rust with string-only methods. */
export class ToronDatabase {
  /**
   * @param {PowerSyncDatabase} database the opened database
   */
  constructor(database) {
    this.database = database;
    this.stopFollowingNetwork = () => {};
  }

  /**
   * Runs one write statement.
   * @param {string} sql the statement
   * @param {string} paramsJson its parameters, as a JSON array
   * @returns {Promise<void>}
   */
  async execute(sql, paramsJson) {
    await this.database.execute(sql, JSON.parse(paramsJson));
  }

  /**
   * Runs several write statements in one transaction.
   * @param {string} statementsJson `[{"sql","params"}]`
   * @returns {Promise<void>}
   */
  async executeBatch(statementsJson) {
    const statements = JSON.parse(statementsJson);
    await this.database.writeTransaction(async (transaction) => {
      for (const statement of statements) {
        await transaction.execute(statement.sql, statement.params);
      }
    });
  }

  /**
   * Runs a query.
   * @param {string} sql the query
   * @param {string} paramsJson its parameters, as a JSON array
   * @returns {Promise<string>} the rows, as a JSON array of objects
   */
  async query(sql, paramsJson) {
    const rows = await this.database.getAll(sql, JSON.parse(paramsJson));
    return JSON.stringify(rows);
  }

  /**
   * Runs a query now and again whenever one of the tables it reads changes.
   * @param {string} sql the query
   * @param {string} paramsJson its parameters, as a JSON array
   * @param {string[]} tables the tables whose changes re-run the query
   * @param {(rowsJson: string) => void} onRows called with the rows, as a JSON array of objects
   * @param {(message: string) => void} onError called when the query fails
   * @returns {() => void} stops watching
   */
  watch(sql, paramsJson, tables, onRows, onError) {
    const controller = new AbortController();
    this.database.watch(
      sql,
      JSON.parse(paramsJson),
      {
        onResult: (result) => onRows(JSON.stringify(result.array ?? [])),
        onError: (error) => onError(String(error?.message ?? error)),
      },
      { signal: controller.signal, throttleMs: 30, tables },
    );
    return () => controller.abort();
  }

  /**
   * Calls `onStatus` with the current sync status, then on every change.
   * @param {(statusJson: string) => void} onStatus receives the status as JSON
   * @returns {() => void} stops listening
   */
  watchStatus(onStatus) {
    onStatus(statusToJson(this.database.currentStatus));
    return this.database.registerListener({
      statusChanged: (status) => onStatus(statusToJson(status)),
    });
  }

  /**
   * Connects to the PowerSync service and keeps syncing in the background.
   * @param {string} endpoint the PowerSync service URL
   * @param {() => Promise<string | undefined>} fetchToken returns an access token, or nothing when none can be had now
   * @param {(crudJson: string) => Promise<void>} uploadTransaction uploads one transaction; rejects to retry it later
   * @param {number} retryDelayMs wait before retrying a failed connection or upload
   * @returns {Promise<void>}
   */
  async connect(endpoint, fetchToken, uploadTransaction, retryDelayMs) {
    const database = this.database;
    const connector = {
      async fetchCredentials() {
        const token = await fetchToken();
        if (!token) {
          // Throwing (rather than returning null) makes the SDK retry later, e.g. once back online.
          throw new Error('No access token available');
        }
        return { endpoint, token };
      },
      async uploadData() {
        for (;;) {
          const transaction = await database.getNextCrudTransaction();
          if (!transaction) {
            return;
          }
          await uploadTransaction(crudToJson(transaction));
          await transaction.complete();
        }
      },
    };
    // WebKitGTK (the Linux application) holds back the end of an HTTP stream until more data comes,
    // which delays each synchronization by up to 20 seconds. WebSocket messages arrive at once, but
    // some reverse proxies refuse them, so the other browsers keep the HTTP stream.
    const options = {
      retryDelayMs,
      crudUploadThrottleMs: 200,
      connectionMethod: isWebKitGtk(navigator.userAgent)
        ? SyncStreamConnectionMethod.WEB_SOCKET
        : SyncStreamConnectionMethod.HTTP,
    };
    this.stopFollowingNetwork();
    const goOffline = () => database.disconnect();
    const goOnline = () => database.connect(connector, options);
    window.addEventListener('offline', goOffline);
    window.addEventListener('online', goOnline);
    this.stopFollowingNetwork = () => {
      window.removeEventListener('offline', goOffline);
      window.removeEventListener('online', goOnline);
      this.stopFollowingNetwork = () => {};
    };
    // The browser says when the device loses or regains its network: stop syncing at once (so the
    // status reads "offline") and connect again as soon as it is back.
    if (navigator.onLine) {
      await goOnline();
    }
  }

  /**
   * Stops syncing; local data is kept.
   * @returns {Promise<void>}
   */
  async disconnect() {
    this.stopFollowingNetwork();
    await this.database.disconnect();
  }

  /**
   * Stops syncing and closes the database.
   * @returns {Promise<void>}
   */
  async close() {
    this.stopFollowingNetwork();
    await this.database.close();
  }
}

/**
 * Opens and initializes a PowerSync database.
 * @param {string} fileName the SQLite file name
 * @param {string} schemaJson the schema, see {@link buildSchema}
 * @param {string} workerUrl URL of the PowerSync worker script
 * @param {boolean} shareAcrossTabs whether one shared worker serves every tab (false: one dedicated worker per tab)
 * @returns {Promise<PowerSyncDatabase>} the initialized database
 */
async function initDatabase(fileName, schemaJson, workerUrl, shareAcrossTabs) {
  const database = new PowerSyncDatabase({
    schema: buildSchema(schemaJson),
    database: { dbFilename: fileName, worker: workerUrl, enableMultiTabs: shareAcrossTabs },
    sync: { worker: workerUrl },
    flags: { enableMultiTabs: shareAcrossTabs },
  });
  try {
    await database.init();
  } catch (error) {
    await database.close({ disconnect: false }).catch(() => {});
    throw error;
  }
  return database;
}

/**
 * Opens (creating it if needed) a local PowerSync database. Tabs share one worker when the browser
 * lets that worker start; otherwise (some embedded browsers refuse its network requests) each tab
 * runs its own, so the app still works.
 * @param {string} fileName the SQLite file name, one per user
 * @param {string} schemaJson the schema, see {@link buildSchema}
 * @param {string} workerUrl URL of the PowerSync worker script served with this module
 * @returns {Promise<ToronDatabase>} the opened database
 */
export async function openDatabase(fileName, schemaJson, workerUrl) {
  try {
    return new ToronDatabase(await initDatabase(fileName, schemaJson, workerUrl, true));
  } catch {
    return new ToronDatabase(await initDatabase(fileName, schemaJson, workerUrl, false));
  }
}
