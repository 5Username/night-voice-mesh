package dtn

// Metadata-only event packet. Deliberately contains no audio.
type EventPacket struct {
	NodeID     string
	Timestamp  int64 // Unix seconds
	Class      string
	Confidence float32
	// Optional non-invertible summary; never a waveform
	FeatureSummary []float32
}
