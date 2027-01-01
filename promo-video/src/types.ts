/** promo-timeline.json 与合成 props 的类型。 */

export type TimelineKind = 'tap' | 'type' | 'mark';

export interface TimelineEvent {
  /** 相对录制开始（同步闪光之后）的秒数 */
  t: number;
  kind: TimelineKind;
  /** 设备坐标（pt），无坐标的事件为 0 */
  x: number;
  y: number;
  label: string;
}

export interface Timeline {
  scene: string;
  /** 同步闪光瞬间的 Unix 时间戳（秒） */
  startedAt?: number;
  /** 有效时长（秒），从同步闪光算起 */
  duration: number;
  events: TimelineEvent[];
  /** 录屏里洋红同步帧的时间（秒），由 record 脚本写入 */
  syncVideoTime?: number;
  /** 录屏开始录制时的 Unix 时间戳（秒） */
  recordStartedAt?: number;
}

export interface Caption {
  /** 起始秒（视频时间轴，0 = 视频第 0 帧） */
  start: number;
  /** 结束秒；不写则持续到下一个字幕/片尾 */
  end?: number;
  /** 主标题（大字） */
  title: string;
  /** 主标题里需要高亮的关键词（可选） */
  highlight?: string;
  /** 标题上方的小标签（可选） */
  tag?: string;
  /** 副标题（小字，可选） */
  subtitle?: string;
}

export interface Callout {
  /** 起始秒（视频时间轴） */
  start: number;
  /** 结束秒 */
  end: number;
  /** 贴纸文案（保持简短） */
  text: string;
  side: 'left' | 'right';
  /** 贴纸顶部位置（画布 px） */
  y: number;
}

export interface SceneClip {
  id: string;
  /** 录屏视频（public/ 下相对路径）；与 image 二选一 */
  recording?: string;
  /** 静态界面截图（public/ 下相对路径）；功能页展示用 */
  image?: string;
  /** 录屏时间线 JSON；视频场景用于同步与触控涟漪 */
  timeline?: string | Timeline;
  /** 在合成时间轴上的起止秒 */
  start: number;
  end: number;
  /** 录屏对齐：合成时间 recordingStart 对应录屏 sync 时刻（缺省 = start） */
  recordingStart?: number;
  /** 本场景右上角标签（缺省沿用全局 badge） */
  badge?: string;
  /** 手机倾斜角度（度）：功能页打斜展示，0 表示竖直 */
  tilt?: number;
}

export interface MascotLine {
  /** 起始秒（视频时间轴） */
  start: number;
  /** 结束秒 */
  end: number;
  /** 小狐狸气泡里的短句 */
  text: string;
  /** 小狐狸停靠位置 (x, y)，y 为脚底；缺省用正下方中央 */
  x?: number;
  y?: number;
  /** 落地时的小动作：wave 挥手 / jump 蹦一下 / point 指向 / spin 转一圈 */
  action?: 'wave' | 'jump' | 'point' | 'spin' | 'idle';
  /** 小狐狸朝向：true 左右镜像 */
  flip?: boolean;
}

export interface VoiceLine {
  /** public/ 下的音频路径 */
  src: string;
  /** 合成时间（秒） */
  start: number;
  /** 合成时间（秒） */
  end: number;
  text?: string;
}

export interface EndCardProps {
  /** 开始进入的秒数 */
  start: number;
  title?: string;
  tagline?: string;
  features?: string[];
  footnote?: string;
}

export interface PromoProps {
  /** 多场景时间线；为空时退回单录屏 recording/timeline */
  clips?: SceneClip[];
  /** public/ 下的录屏文件名，如 "recordings/demo.mp4"；缺省时显示占位屏 */
  recording?: string;
  /** public/ 下的时间线 JSON 文件名，如 "recordings/demo.timeline.json"；也可直接传对象 */
  timeline?: string | Timeline;
  /** 没有时间线时的兜底时长（帧），当前仅作说明用；时长由 Root 的 durationInFrames 决定 */
  durationInFrames?: number;
  /** 录屏在竖版画布上的开始时间（秒）；0 = 从片头即出现 */
  recordingStart?: number;
  /** 字幕表 */
  captions?: Caption[];
  /** 贴纸式功能标注 */
  callouts?: Callout[];
  /** 片尾品牌卡 */
  endCard?: EndCardProps;
  /** Edge 朗读清单：public/ 下 JSON 路径或直接传数组 */
  voiceover?: string | VoiceLine[];
  /** 小狐狸讲解气泡的台词 */
  mascotLines?: MascotLine[];
  /** 录屏里同步闪光（洋红帧）的秒数；留空则用 timeline.syncVideoTime */
  syncVideoTime?: number;
  /** 品牌条文字（左上角） */
  brand?: string;
  /** 右上角标签文字 */
  badge?: string;
  /** 背景音乐（public/ 下的相对路径） */
  audio?: string;
  /** 是否叠加模拟触控涟漪 */
  showTouches?: boolean;
  /** 是否显示手机模型外壳；false 时只铺录屏 */
  showFrame?: boolean;
}
