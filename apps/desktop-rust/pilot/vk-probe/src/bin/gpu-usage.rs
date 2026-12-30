use windows::{
    Wdk::Graphics::Direct3D::*,
    Win32::{Foundation::CloseHandle, Graphics::Dxgi::*, System::Threading::*},
};
fn main() -> windows::core::Result<()> {
    let pid = std::env::args()
        .nth(1)
        .expect("pid")
        .parse()
        .expect("numeric pid");
    // SAFETY: Query the GPU statistics for a live test process using its query-only
    // handle. Each union member is read only after the corresponding query succeeds.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let desc = factory.EnumAdapters1(0)?.GetDesc1()?;
        let mut q = D3DKMT_QUERYSTATISTICS {
            Type: D3DKMT_QUERYSTATISTICS_ADAPTER,
            AdapterLuid: desc.AdapterLuid,
            ..Default::default()
        };
        D3DKMTQueryStatistics(&raw mut q).ok()?;
        let n = q.QueryResult.AdapterInformation.NbSegments;
        assert!((1..=128).contains(&n));
        q.hProcess = OpenProcess(PROCESS_QUERY_INFORMATION, false, pid)?;
        q.Type = D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT;
        let mut committed = 0;
        for id in 0..n {
            q.Anonymous.QueryProcessSegment =
                D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT { SegmentId: id };
            D3DKMTQueryStatistics(&raw mut q).ok()?;
            committed += q.QueryResult.ProcessSegmentInformation.BytesCommitted;
        }
        q.Type = D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT_GROUP;
        let mut usage = 0;
        for group in [
            D3DKMT_MEMORY_SEGMENT_GROUP_LOCAL,
            D3DKMT_MEMORY_SEGMENT_GROUP_NON_LOCAL,
        ] {
            q.Anonymous.QueryProcessSegmentGroup = group;
            D3DKMTQueryStatistics(&raw mut q).ok()?;
            usage += q.QueryResult.ProcessSegmentGroupInformation.Usage;
        }
        CloseHandle(q.hProcess)?;
        println!(
            "{committed},{usage},luid_0x{:08x}_0x{:08x}",
            desc.AdapterLuid.HighPart, desc.AdapterLuid.LowPart
        );
    }
    Ok(())
}
