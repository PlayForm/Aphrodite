//! `AppState` fixtures. The 47-field literal lives in one place so a new field
//! touches one test file, not eighty.

pub mod FailingCCR;
pub mod WithCCR;
pub mod WithLimit;

use std::{
	collections::VecDeque,
	num::NonZeroUsize,
	sync::atomic::{AtomicBool, AtomicU64, AtomicUsize},
};

use reqwest::Client as HttpClient;
use tokio_util::task::TaskTracker;

pub(crate) use self::{FailingCCR::Fn as FailingCCR, WithCCR::Fn as WithCCR, WithLimit::Fn as WithLimit};
use crate::{
	Configuration::Proxy::Mode::Enum as ProxyMode,
	Transport::{
		State::Struct as AppState,
		Threshold::{
			Cache::Const as Cache,
			InitialExpand::Const as InitialExpand,
			InitialFill::Fn as InitialFill,
			InitialRatio::Const as InitialRatio,
			Inline::Const as Inline,
			Token::Const as Token,
		},
	},
};

pub(crate) fn TestState() -> AppState {
	use std::{collections::HashMap, sync::Mutex};
	AppState {
		Client:HttpClient::new(),
		StreamClient:HttpClient::new(),
		APIURL:"https://upstream-openai.com".into(),
		Model:"default-model".into(),
		APIKey:"test".into(),
		ccr:None,
		AddMarkers:false,
		Mode:ProxyMode::Cache,
		ToolRelay:false,
		NotifyURL:None,
		NotifyKey:None,
		Dev:false,
		RequestsTotal:AtomicU64::new(0),
		RequestsCompressed:AtomicU64::new(0),
		TokensSaved:AtomicU64::new(0),
		BytesSaved:AtomicU64::new(0),
		CCRHits:AtomicU64::new(0),
		CCRMisses:AtomicU64::new(0),
		CCRCreated:AtomicU64::new(0),
		RelayCalls:AtomicU64::new(0),
		RatioEma:AtomicU64::new(InitialRatio),
		RequestHistory:Mutex::new(VecDeque::new()),
		InlineCCR:Mutex::new(lru::LruCache::new(NonZeroUsize::new(1024).unwrap())),
		LatencyBuckets:[
			AtomicU64::new(0),
			AtomicU64::new(0),
			AtomicU64::new(0),
			AtomicU64::new(0),
			AtomicU64::new(0),
		],
		TotalLatency:AtomicU64::new(0),
		LastErrors:Mutex::new(VecDeque::new()),
		Compressions:Mutex::new(HashMap::new()),
		ResponseCache:Mutex::new(lru::LruCache::new(NonZeroUsize::new(128).unwrap())),
		CacheTtl:std::time::Duration::from_secs(3600),
		CacheHits:AtomicU64::new(0),
		CacheMisses:AtomicU64::new(0),
		FillPct:AtomicU64::new(InitialFill()),
		TaskTracker:TaskTracker::new(),
		InlineHits:AtomicU64::new(0),
		InlineMisses:AtomicU64::new(0),
		RelaySuccess:AtomicU64::new(0),
		RelayFailure:AtomicU64::new(0),
		NotifySuccess:AtomicU64::new(0),
		NotifyFailure:AtomicU64::new(0),
		UpstreamErrors4xx:AtomicU64::new(0),
		UpstreamErrors5xx:AtomicU64::new(0),
		UpstreamTimeouts:AtomicU64::new(0),
		ConnectErrors:AtomicU64::new(0),
		OtherErrors:AtomicU64::new(0),
		StreamErrors:AtomicU64::new(0),
		RequestBytes:AtomicU64::new(0),
		ResponseBytes:AtomicU64::new(0),
		UpstreamLatency:AtomicU64::new(0),
		UpstreamHealth:std::sync::Mutex::new(None),
		CacheThreshold:AtomicUsize::new(Cache),
		TokenThreshold:AtomicUsize::new(Token),
		InlineThreshold:AtomicUsize::new(Inline),
		CodeMultiplier:AtomicU64::new(300),
		AutoExpand:AtomicBool::new(false),
		ExpandLimit:AtomicUsize::new(InitialExpand),
		BodyLimit:None,
	}
}
