import React from 'react';

const GradeSelect = ({ grades, selectedGrade, onSelect }) => {
  return (
    <div className="grade-select">
      <h3>Select Grade</h3>
      <select 
        value={selectedGrade || ''} 
        onChange={(e) => onSelect(e.target.value)}
      >
        <option value="">Select a grade</option>
        {grades.map((grade, index) => (
          <option key={index} value={grade}>{grade}</option>
        ))}
      </select>
    </div>
  );
};

export default GradeSelect;