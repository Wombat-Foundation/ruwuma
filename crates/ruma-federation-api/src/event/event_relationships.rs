//! `POST /_matrix/federation/unstable/event_relationships`
//!
//! [MSC2836](https://github.com/matrix-org/matrix-spec-proposals/pull/2836)

pub mod unstable {
    //! `/unstable/` ([MSC])
    //!
    //! [MSC]: https://github.com/matrix-org/matrix-spec-proposals/pull/2836

    use ruma_common::{
        api::{request, response, Metadata},
        metadata, OwnedEventId, OwnedRoomId,
    };
    use serde_json::value::RawValue as RawJsonValue;

    const METADATA: Metadata = metadata! {
        method: POST,
        rate_limited: false,
        authentication: ServerSignatures,
        history: {
            unstable => "/_matrix/federation/unstable/event_relationships",
        }
    };

    /// Request type for the `event_relationships` endpoint.
    #[request]
    pub struct Request {
        /// The anchor point for the search.
        pub event_id: OwnedEventId,

        /// A hint used to work out which servers may have the anchor event.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub room_id: Option<OwnedRoomId>,

        /// How far to walk the DAG. Negative is unbounded.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub max_depth: Option<i64>,

        /// How many siblings to walk at each level. Negative is unbounded.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub max_breadth: Option<i64>,

        /// The maximum number of events to return.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub limit: Option<i64>,

        /// Whether to walk the DAG depth-first or breadth-first.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub depth_first: Option<bool>,

        /// Whether to select nodes at the same level newest-first.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub recent_first: Option<bool>,

        /// Whether to include the parent of `event_id` in the response.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub include_parent: Option<bool>,

        /// Whether to include the immediate children of `event_id` in the response.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub include_children: Option<bool>,

        /// The direction to walk the DAG in.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub direction: Option<String>,

        /// An opaque pagination token from a previous response.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub batch: Option<String>,
    }

    /// Response type for the `event_relationships` endpoint.
    #[response]
    #[derive(Default)]
    pub struct Response {
        /// The returned events, ordered by closeness to the anchor point.
        pub events: Vec<Box<RawJsonValue>>,

        /// A token to retrieve the next batch of events, if the response was limited.
        #[serde(skip_serializing_if = "Option::is_none")]
        pub next_batch: Option<String>,

        /// Whether there are more events to return because `limit` was reached.
        pub limited: bool,

        /// The auth events required to authenticate the events in `events`.
        pub auth_chain: Vec<Box<RawJsonValue>>,
    }
}
