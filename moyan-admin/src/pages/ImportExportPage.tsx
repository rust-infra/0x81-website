import {
  exportVocabularyExcel,
  exportVocabularyJson,
  downloadVocabularyTemplate,
  importVocabulary,
  ImportValidationError,
  type ImportErrorItem,
  type ImportMode,
  type ImportResult,
} from "@/api/admin";
import PageHeader from "@/components/PageHeader";
import {
  DownloadOutlined,
  ExportOutlined,
  FileExcelOutlined,
  UploadOutlined,
} from "@ant-design/icons";
import {
  Alert,
  Button,
  Modal,
  Radio,
  Space,
  Table,
  Typography,
  Upload,
  message,
} from "antd";
import type { ColumnsType } from "antd/es/table";
import type { UploadFile } from "antd/es/upload/interface";
import { useState } from "react";
import { useNavigate } from "react-router-dom";

const errorColumns: ColumnsType<ImportErrorItem> = [
  { title: "工作表", dataIndex: "sheet", key: "sheet", width: 120 },
  { title: "行", dataIndex: "row", key: "row", width: 70 },
  { title: "字段", dataIndex: "field", key: "field", width: 120 },
  { title: "说明", dataIndex: "message", key: "message" },
];

export default function ImportExportPage() {
  const navigate = useNavigate();
  const [mode, setMode] = useState<ImportMode>("merge");
  const [fileList, setFileList] = useState<UploadFile[]>([]);
  const [importing, setImporting] = useState(false);
  const [downloading, setDownloading] = useState<string | null>(null);
  const [importErrors, setImportErrors] = useState<ImportErrorItem[]>([]);
  const [importErrorMessage, setImportErrorMessage] = useState<string | null>(null);
  const [importResult, setImportResult] = useState<ImportResult | null>(null);
  const [confirmOpen, setConfirmOpen] = useState(false);

  const runDownload = async (
    key: string,
    action: () => Promise<void>,
    successMessage: string,
  ) => {
    setDownloading(key);
    try {
      await action();
      message.success(successMessage);
    } catch (err) {
      message.error(err instanceof Error ? err.message : "下载失败");
    } finally {
      setDownloading(null);
    }
  };

  const performImport = async (file: File) => {
    setImporting(true);
    setImportErrors([]);
    setImportErrorMessage(null);
    setImportResult(null);

    try {
      const result = await importVocabulary(file, mode);
      setImportResult(result);
      setFileList([]);
      message.success("导入成功");
    } catch (err) {
      if (err instanceof ImportValidationError) {
        setImportErrors(err.errors);
        setImportErrorMessage(err.message);
        message.error(err.message);
      } else {
        message.error(err instanceof Error ? err.message : "导入失败");
      }
    } finally {
      setImporting(false);
    }
  };

  const handleImportClick = () => {
    const file = fileList[0]?.originFileObj;
    if (!file) {
      message.warning("请先选择 Excel 文件");
      return;
    }

    if (mode === "replace_deck") {
      setConfirmOpen(true);
      return;
    }

    void performImport(file);
  };

  const handleConfirmImport = () => {
    const file = fileList[0]?.originFileObj;
    setConfirmOpen(false);
    if (file) {
      void performImport(file);
    }
  };

  return (
    <div>
      <PageHeader
        title="导入导出"
        description="把 Excel 词库导入系统，或导出当前内容做备份。"
      />

      <div className="import-layout">
        <section className="surface-panel import-layout__main">
          <div className="section-head">
            <div>
              <h2>导入词库</h2>
              <p>按词库名称匹配；导入结果会直接进入系统词库。</p>
            </div>
          </div>

          <div className="form-block">
            <span className="form-block__label">导入方式</span>
            <Radio.Group
              className="choice-group"
              value={mode}
              onChange={(e) => setMode(e.target.value as ImportMode)}
            >
              <Radio value="merge">
                <span className="choice-body">
                  <strong>合并更新</strong>
                  <span>
                    按词库名称新增或更新卡片；未出现在文件里的卡片保持不变。
                  </span>
                </span>
              </Radio>
              <Radio value="replace_deck">
                <span className="choice-body">
                  <strong>替换词库</strong>
                  <span>
                    清空命中的词库卡片后按文件全量写入；不可撤销。
                  </span>
                </span>
              </Radio>
            </Radio.Group>
          </div>

          {mode === "replace_deck" ? (
            <Alert
              type="warning"
              showIcon
              message="替换会清空命中词库的现有卡片"
              description="只影响 Excel 中出现的词库；建议先到「模板与备份」导出一份当前内容。"
              style={{ marginBottom: 16 }}
            />
          ) : null}

          <div className="form-block">
            <span className="form-block__label">Excel 文件</span>
            <Upload
              accept=".xlsx,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
              maxCount={1}
              fileList={fileList}
              beforeUpload={() => false}
              onChange={({ fileList: nextList }) => setFileList(nextList)}
            >
              <Button icon={<UploadOutlined />}>选择 Excel 文件</Button>
            </Upload>
            <Typography.Text type="secondary" className="form-block__hint">
              只支持 .xlsx；首次导入建议先下载右侧模板。
            </Typography.Text>
          </div>

          <Space wrap>
            <Button
              type="primary"
              loading={importing}
              disabled={fileList.length === 0}
              onClick={handleImportClick}
            >
              开始导入
            </Button>
            {fileList.length > 0 ? (
              <Button onClick={() => setFileList([])}>移除文件</Button>
            ) : null}
          </Space>

          {importResult ? (
            <Alert
              type="success"
              showIcon
              style={{ marginTop: 20 }}
              message="导入完成"
              description={
                <div className="result-grid">
                  <span>新建词库 {importResult.created_decks} 个</span>
                  <span>更新词库 {importResult.updated_decks} 个</span>
                  <span>新建卡片 {importResult.created_cards} 张</span>
                  <span>更新卡片 {importResult.updated_cards} 张</span>
                </div>
              }
              action={
                <Button size="small" onClick={() => navigate("/decks")}>
                  查看词库
                </Button>
              }
            />
          ) : null}

          {importErrors.length > 0 ? (
            <Alert
              type="error"
              showIcon
              style={{ marginTop: 20 }}
              message={
                importErrorMessage ??
                `导入失败（${importErrors.length} 条错误）`
              }
              description={
                <>
                  <div>修正 Excel 中对应行列后，重新选择文件导入。</div>
                  <Table
                    rowKey={(record) =>
                      `${record.sheet}-${record.row}-${record.field}`
                    }
                    size="small"
                    columns={errorColumns}
                    dataSource={importErrors}
                    pagination={false}
                    style={{ marginTop: 12 }}
                  />
                </>
              }
            />
          ) : null}
        </section>

        <aside className="surface-panel import-layout__side">
          <div className="section-head">
            <div>
              <h2>模板与备份</h2>
              <p>这些操作不会修改线上数据。</p>
            </div>
          </div>
          <div className="export-list">
            <div className="export-item">
              <div>
                <strong>Excel 模板</strong>
                <span>按模板字段整理后再导入。</span>
              </div>
              <Button
                icon={<DownloadOutlined />}
                loading={downloading === "template"}
                onClick={() =>
                  void runDownload(
                    "template",
                    downloadVocabularyTemplate,
                    "模板已下载",
                  )
                }
              >
                下载模板
              </Button>
            </div>
            <div className="export-item">
              <div>
                <strong>Excel 导出</strong>
                <span>查看或人工编辑当前全部词库。</span>
              </div>
              <Button
                icon={<FileExcelOutlined />}
                loading={downloading === "excel"}
                onClick={() =>
                  void runDownload(
                    "excel",
                    exportVocabularyExcel,
                    "Excel 已导出",
                  )
                }
              >
                导出 Excel
              </Button>
            </div>
            <div className="export-item">
              <div>
                <strong>JSON 备份</strong>
                <span>用于程序化备份或迁移。</span>
              </div>
              <Button
                icon={<ExportOutlined />}
                loading={downloading === "json"}
                onClick={() =>
                  void runDownload(
                    "json",
                    exportVocabularyJson,
                    "JSON 已导出",
                  )
                }
              >
                导出 JSON
              </Button>
            </div>
          </div>
        </aside>
      </div>

      <Modal
        title="确认替换词库？"
        open={confirmOpen}
        onCancel={() => setConfirmOpen(false)}
        onOk={handleConfirmImport}
        okText="确认替换并导入"
        cancelText="取消"
        okButtonProps={{ danger: true }}
      >
        <Typography.Paragraph>
          会对 Excel 中出现的词库：更新词库信息后清空该词库全部卡片，再按文件全量写入；未出现在文件中的词库不受影响。
        </Typography.Paragraph>
        <Typography.Paragraph type="secondary">
          此操作不可撤销，请先确认已导出备份。
        </Typography.Paragraph>
      </Modal>
    </div>
  );
}
