package com.gmail.golovkobalak.tripservice.repo;

import com.gmail.golovkobalak.tripservice.model.SonarData;
import com.mongodb.RequestContext;
import org.springframework.data.mongodb.repository.MongoRepository;
import org.springframework.data.mongodb.repository.Query;
import org.springframework.stereotype.Repository;

import java.util.List;

@Repository
public interface SonarDataRepository extends MongoRepository<SonarData, String> {
    @Query("""
            db.sonarData.find({
            tripId: tripId
            })
            """)
    List<SonarData> findByTripId(String tripId);

    @Query("""
            db.sonarData.find({
                $and: [{
                    latitude: {$gt: south}
                }, {
                    latitude: {$lt: north}
                }, {
                    longitude: {$gt: west}
                }, {
                    longitude: {$lt: east}
                }
                ]
            })
            """)
    List<SonarData> findByBox(double south, double north, double west, double east);
}
